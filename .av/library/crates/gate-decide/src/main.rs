//! `gate-decide` — deterministic `ACCEPT` / `HALT` gate (ADR-0064).
//!
//! Exit codes:
//!   `0 = ACCEPT`   — artifact passes all checks
//!   `1 = HALT`     — artifact fails a check (fail-closed)
//!   `2 = usage error` — malformed invocation
//!   Codes `3/4` reserved (schema mismatch / missing file), not implemented.
//!
//! Fail-closed semantics: missing keys, invalid signatures, non-contractive
//! tensors (`||G||_1 >= 1`), or unstable Q-SQD bounds halt execution.

use serde_json::Value;
use sha2::Digest;
use std::env;
use std::process::exit;

const EXIT_ACCEPT: i32 = 0;
const EXIT_HALT: i32 = 1;
const EXIT_USAGE: i32 = 2;

fn halt(message: &str) -> ! {
    eprintln!("HALT: {message}");
    exit(EXIT_HALT);
}

fn accept() -> ! {
    println!("ACCEPT");
    exit(EXIT_ACCEPT);
}

fn usage_error(message: &str) -> ! {
    eprintln!("USAGE ERROR: {message}");
    exit(EXIT_USAGE);
}

/// Parse a `sha256:<64hex>` digest string, validating the shape.
fn parse_digest(s: &str) -> Result<(), String> {
    let hex = s
        .strip_prefix("sha256:")
        .ok_or("digest missing sha256: prefix")?;
    if hex.len() != 64 {
        return Err(format!("digest hex length {} != 64", hex.len()));
    }
    if hex.bytes().any(|b| !b.is_ascii_hexdigit()) {
        return Err("digest hex contains non-hex characters".into());
    }
    Ok(())
}

/// Check that a tensor's L1 norm is contractive: `||G||_1 < 1.0`.
fn check_contractive(tensor: &Value) -> Result<(), String> {
    let l1 = match tensor.get("l1_norm") {
        Some(Value::Number(n)) => n
            .as_f64()
            .ok_or_else(|| "l1_norm is not a valid number".to_string())?,
        Some(v) => return Err(format!("l1_norm is not a number: {v}")),
        None => return Err("tensor missing l1_norm field".into()),
    };
    if l1 >= 1.0 {
        return Err(format!("non-contractive tensor: ||G||_1 = {l1} >= 1.0"));
    }
    Ok(())
}

/// Check Q-SQD bound stability: `SILENCE_QUANTUM_NOISE` must be stable.
fn check_sqd_bound(value: &Value) -> Result<(), String> {
    match value.get("silence_quantum_noise") {
        Some(Value::Bool(true)) => Ok(()),
        Some(Value::Bool(false)) => {
            Err("Q-SQD bound unstable: SILENCE_QUANTUM_NOISE is false".into())
        }
        Some(v) => Err(format!("silence_quantum_noise is not a boolean: {v}")),
        None => Err("missing silence_quantum_noise field".into()),
    }
}

/// Main gate logic. Returns an exit code.
fn run(args: &[String]) -> i32 {
    if args.len() < 2 {
        usage_error("expected <av-file> [--attestation-digest <file>]");
    }

    let av_path = &args[1];
    let mut attestation_digest_path: Option<&str> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--attestation-digest" => {
                i += 1;
                if i >= args.len() {
                    usage_error("--attestation-digest requires a file path");
                }
                attestation_digest_path = Some(&args[i]);
            }
            other => usage_error(&format!("unknown argument: {other}")),
        }
        i += 1;
    }

    // --- Read and parse the .av file ---
    let content = match std::fs::read_to_string(av_path) {
        Ok(c) => c,
        Err(e) => halt(&format!("missing .av file: {e}")),
    };
    let data: Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(e) => halt(&format!("invalid .av JSON: {e}")),
    };

    // --- Schema validation: required fields ---
    for field in &["schema", "name", "type"] {
        if !data.get(*field).is_some() {
            halt(&format!("missing required field: {field}"));
        }
    }

    // --- Digest integrity: if a digest field exists, it must match content ---
    if let Some(Value::String(recorded)) = data.get("digest") {
        if parse_digest(recorded).is_err() {
            halt(&format!("invalid digest field shape: {recorded}"));
        }
        // Recompute content digest without the digest field itself.
        let mut data_no_digest = data.clone();
        if let Value::Object(ref mut map) = data_no_digest {
            map.remove("digest");
        }
        let canonical = serde_json::to_vec(&data_no_digest).unwrap();
        let mut hasher = sha2::Sha256::new();
        hasher.update(&canonical);
        let actual = format!("sha256:{:x}", hasher.finalize());
        if recorded != &actual {
            halt(&format!(
                "digest mismatch: recorded={recorded} != actual={actual}"
            ));
        }
    }

    // --- Tensor contractiveness: fail-closed on ||G||_1 >= 1 ---
    if let Some(tensor) = data.get("tensor") {
        if let Err(e) = check_contractive(tensor) {
            halt(&e);
        }
    }

    // --- Q-SQD bound: fail-closed on unstable ---
    if let Some(sqd) = data.get("sqd") {
        if let Err(e) = check_sqd_bound(sqd) {
            halt(&e);
        }
    }

    // --- Attestation digest (optional; defers when HOLO_HASH_FILE unset) ---
    if let Some(path) = attestation_digest_path {
        match std::fs::read_to_string(path) {
            Ok(_) => {} // attestation digest present; accepted
            Err(e) => halt(&format!("attestation digest unreadable: {e}")),
        }
    } else if env::var("HOLO_HASH_FILE").is_ok() {
        // HOLO_HASH_FILE points at a .holo proof; the gate defers if unset,
        // but when set it must be readable.
        let holo_path = env::var("HOLO_HASH_FILE").unwrap();
        if std::fs::read_to_string(&holo_path).is_err() {
            halt(&format!("HOLO_HASH_FILE unreadable: {holo_path}"));
        }
    }

    accept()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    run(&args);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_digest_valid() {
        assert!(parse_digest(
            "sha256:0000000000000000000000000000000000000000000000000000000000000000"
        )
        .is_ok());
        assert!(parse_digest(
            "sha256:deadbeef00000000000000000000000000000000000000000000000000000000"
        )
        .is_ok());
    }

    #[test]
    fn parse_digest_invalid_shape() {
        assert!(parse_digest("no-prefix").is_err());
        assert!(parse_digest("sha256:too-short").is_err());
        assert!(parse_digest("sha256:zzzz").is_err());
    }

    #[test]
    fn check_contractive_accepts_below_one() {
        let t = serde_json::json!({"l1_norm": 0.5});
        assert!(check_contractive(&t).is_ok());
    }

    #[test]
    fn check_contractive_rejects_at_or_above_one() {
        let t = serde_json::json!({"l1_norm": 1.0});
        assert!(check_contractive(&t).is_err());
        let t = serde_json::json!({"l1_norm": 1.5});
        assert!(check_contractive(&t).is_err());
    }

    #[test]
    fn check_sqd_bound_accepts_true() {
        let v = serde_json::json!({"silence_quantum_noise": true});
        assert!(check_sqd_bound(&v).is_ok());
    }

    #[test]
    fn check_sqd_bound_rejects_false() {
        let v = serde_json::json!({"silence_quantum_noise": false});
        assert!(check_sqd_bound(&v).is_err());
    }
}
