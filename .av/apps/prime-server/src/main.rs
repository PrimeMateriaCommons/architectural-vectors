//! Prime Server - Polyglot Rust/Node gateway for Architectural Vectors

mod av_name;
mod av_record;
mod peer_store;
mod relay;
mod tinyurl;

use axum::{routing::get, Router};
use clap::Parser;
use std::path::PathBuf;
#[cfg(target_arch = "aarch64")]
use std::os::raw::c_ulong;
use tokio::process::Command;
use tracing::{error, info, Level};
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "prime-server", version, about = "Prime Server - AV Gateway")]
struct Args {
    /// Bind address for Rust health/metrics gateway
    #[arg(long, default_value = "0.0.0.0:8080")]
    addr: String,

    /// Log level
    #[arg(short, long, default_value = "info")]
    log_level: String,

    /// Path to prime-server directory containing dist/server.js
    #[arg(long, env = "PRIME_SERVER_DIR")]
    server_dir: Option<PathBuf>,

    /// Run the Rust health/metrics gateway only, without spawning the Node
    /// mail server (used by the distroless/cc image which ships no node).
    #[arg(long, env = "PRIME_GATEWAY_ONLY")]
    gateway_only: bool,

    /// Force scalar reference path even when vector instructions are detected
    /// at startup. Overrides runtime ISA dispatch; used for rollback.
    #[arg(long, env = "PRIME_VECTOR_FORCE_SCALAR")]
    force_scalar: bool,
}

fn resolve_server_entry(server_dir: Option<&PathBuf>) -> PathBuf {
    let base = server_dir
        .cloned()
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    base.join("dist").join("server.js")
}

// ISA tier detected at container startup via CPUID / getauxval / hwprobe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isatier {
    Scalar,
    Avx2,
    Avx512Vnni,
    Neon,
    NeonDotprod,
    Sve,
    Unknown,
}

impl std::fmt::Display for Isatier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Isatier::Scalar => write!(f, "scalar"),
            Isatier::Avx2 => write!(f, "avx2"),
            Isatier::Avx512Vnni => write!(f, "avx512vnni"),
            Isatier::Neon => write!(f, "neon"),
            Isatier::NeonDotprod => write!(f, "neondotprod"),
            Isatier::Sve => write!(f, "sve"),
            Isatier::Unknown => write!(f, "unknown"),
        }
    }
}

/// Detect the ISA tier available on this host at startup.
///
/// - x86-64: CPUID leaf 0x7:0 via `std::arch::is_x86_feature_detected!`
/// - AArch64: `getauxval(AT_HWCAP)` / `AT_HWCAP2` for NEON / dotprod / SVE
/// - Other: `Scalar`
///
/// Never panics; falls back to `Scalar` on any detection failure so the
/// container always boots (ADR-DOCKER-0002 §1, R6).
#[cfg(target_arch = "x86_64")]
fn probe_isa() -> Isatier {
    if std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512vnni")
    {
        return Isatier::Avx512Vnni;
    }
    if std::arch::is_x86_feature_detected!("avx2") {
        return Isatier::Avx2;
    }
    Isatier::Scalar
}

#[cfg(target_arch = "aarch64")]
fn probe_isa() -> Isatier {
    // Raw FFI for getauxval — avoids a libc dependency (ADR-DOCKER-0002 §1).
    extern "C" {
        fn getauxval(type_: c_ulong) -> c_ulong;
    }

    const AT_HWCAP: c_ulong = 16;
    const AT_HWCAP2: c_ulong = 27;

    const HWCAP_ASIMD: c_ulong = 1 << 1;
    const HWCAP2_SVE: c_ulong = 1 << 0;
    const HWCAP2_DOTPROD: c_ulong = 1 << 6;

    unsafe {
        let hwcap = getauxval(AT_HWCAP);
        let hwcap2 = getauxval(AT_HWCAP2);

        if hwcap2 & HWCAP2_SVE != 0 {
            return Isatier::Sve;
        }
        if hwcap & HWCAP_ASIMD != 0 && hwcap2 & HWCAP2_DOTPROD != 0 {
            return Isatier::NeonDotprod;
        }
        if hwcap & HWCAP_ASIMD != 0 {
            return Isatier::Neon;
        }
    }
    Isatier::Scalar
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn probe_isa() -> Isatier {
    Isatier::Scalar
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let level = args.log_level.parse::<Level>().unwrap_or(Level::INFO);
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(level.into()))
        .init();

    // ADR-DOCKER-0002: startup capability probe — log ISA tier before serving.
    let detected = probe_isa();
    let active = if args.force_scalar {
        Isatier::Scalar
    } else {
        detected
    };
    info!("ISA tier: detected={} active={} (PRIME_VECTOR_FORCE_SCALAR={})",
          detected, active, args.force_scalar);

    let entry = resolve_server_entry(args.server_dir.as_ref());

    let tinyurl_store = tinyurl::TinyUrlStore::from_env();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/metrics", get(metrics))
        .route("/", get(root))
        .merge(tinyurl::router(tinyurl_store));

    let listener = tokio::net::TcpListener::bind(&args.addr).await?;
    info!("Starting Rust gateway on {}", args.addr);

    if args.gateway_only {
        info!("Gateway-only mode: skipping Node/TS mail server");
        axum::serve(listener, app).await?;
        return Ok(());
    }

    info!("Spawning Node/TS runtime: {}", entry.display());

    let child = Command::new("node")
        .arg(&entry)
        .kill_on_drop(true)
        .spawn()?;

    let mut child_for_select = child;
    tokio::select! {
        res = axum::serve(listener, app) => {
            res?;
        }
        status = child_for_select.wait() => {
            let status = status?;
            error!("Node/TS runtime exited with status: {}", status);
        }
    }

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}

async fn metrics() -> &'static str {
    "# HELP prime_server_http_requests_total Total HTTP requests served\n\
    # TYPE prime_server_http_requests_total counter\n\
    prime_server_http_requests_total 0\n\
    # HELP prime_server_http_request_duration_seconds HTTP request latency in seconds\n\
    # TYPE prime_server_http_request_duration_seconds histogram\n\
    prime_server_http_request_duration_seconds_bucket{le=\"0.005\"} 0\n\
    prime_server_http_request_duration_seconds_bucket{le=\"+Inf\"} 0\n\
    prime_server_http_request_duration_seconds_sum 0\n\
    prime_server_http_request_duration_seconds_count 0\n\
    # HELP prime_server_health_status Health: 1 healthy, 0 unhealthy\n\
    # TYPE prime_server_health_status gauge\n\
    prime_server_health_status 1\n"
}

async fn root() -> &'static str {
    "Prime Server - Architectural Vectors Polyglot Gateway"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_server_entry() {
        let custom = PathBuf::from("/opt/prime-server");
        assert_eq!(
            resolve_server_entry(Some(&custom)),
            PathBuf::from("/opt/prime-server/dist/server.js")
        );
        assert!(resolve_server_entry(None).ends_with("dist/server.js"));
    }
}
