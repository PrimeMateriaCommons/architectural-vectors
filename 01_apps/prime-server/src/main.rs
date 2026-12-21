//! Prime Server - Polyglot Rust/Node gateway for Architectural Vectors

mod av_name;
mod av_record;
mod peer_store;
mod relay;

use axum::{routing::get, Router};
use clap::Parser;
use std::path::PathBuf;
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
}

fn resolve_server_entry(server_dir: Option<&PathBuf>) -> PathBuf {
    let base = server_dir
        .cloned()
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    base.join("dist").join("server.js")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let level = args.log_level.parse::<Level>().unwrap_or(Level::INFO);
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(level.into()))
        .init();

    let entry = resolve_server_entry(args.server_dir.as_ref());

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/metrics", get(metrics))
        .route("/", get(root));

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
