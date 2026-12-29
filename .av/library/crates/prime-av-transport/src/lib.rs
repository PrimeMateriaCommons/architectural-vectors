//! `prime-av-transport` — verifies `.av` integrity across build and CI/CD boundaries.
//!
//! Content-addressed integrity: every transported `.av` artifact carries a
//! `sha256:<64hex>` digest; transport recomputes and compares fail-closed.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Result of a transport integrity check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportVerdict {
    /// Digest matches; artifact unchanged.
    IntegrityOk,
    /// Digest mismatch; artifact was altered in transit.
    IntegrityBroken,
}

/// Compute `sha256:<hex>` digest of arbitrary bytes.
pub fn digest_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// Compute `sha256:<hex>` digest of a file.
pub fn digest_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("failed to read {path:?}: {e}"))?;
    Ok(digest_bytes(&bytes))
}

/// Verify that an `.av` artifact's recorded `digest` field matches its actual content digest.
/// Returns `TransportVerdict::IntegrityOk` if they match, `IntegrityBroken` otherwise.
pub fn verify_av_integrity(data: &Value) -> TransportVerdict {
    let recorded = match data.get("digest") {
        Some(Value::String(s)) => s.strip_prefix("sha256:").unwrap_or(s).to_string(),
        _ => return TransportVerdict::IntegrityBroken,
    };
    // Remove the digest field before recomputing, since the digest is not an input to itself.
    let mut data_no_digest = data.clone();
    if let Value::Object(ref mut map) = data_no_digest {
        map.remove("digest");
    }
    let canonical = canonical_json(&data_no_digest);
    let actual = digest_bytes(&canonical);
    if recorded == actual {
        TransportVerdict::IntegrityOk
    } else {
        TransportVerdict::IntegrityBroken
    }
}

/// Canonical JSON rendering: sorted keys, compact separators.
fn canonical_json(value: &Value) -> Vec<u8> {
    let mut buf = Vec::new();
    write_canonical(&mut buf, value);
    buf
}

fn write_canonical(buf: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Null => buf.extend_from_slice(b"null"),
        Value::Bool(b) => buf.extend_from_slice(if *b { b"true" } else { b"false" }),
        Value::Number(n) => buf.extend_from_slice(n.to_string().as_bytes()),
        Value::String(s) => {
            buf.push(b'"');
            buf.extend_from_slice(escape_json(s).as_bytes());
            buf.push(b'"');
        }
        Value::Array(arr) => {
            buf.push(b'[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    buf.push(b',');
                }
                write_canonical(buf, item);
            }
            buf.push(b']');
        }
        Value::Object(map) => {
            let mut sorted: Vec<(&String, &Value)> = map.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(b.0));
            buf.push(b'{');
            for (i, (k, v)) in sorted.iter().enumerate() {
                if i > 0 {
                    buf.push(b',');
                }
                buf.extend_from_slice(format!("\"{}\":", escape_json(k)).as_bytes());
                write_canonical(buf, v);
            }
            buf.push(b'}');
        }
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Verify a `.av` file on disk: parse, then check digest integrity.
/// Returns `Ok(TransportVerdict)` or `Err(String)` on parse/read failure.
pub fn verify_av_file(path: &Path) -> Result<TransportVerdict, String> {
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("failed to read {path:?}: {e}"))?;
    let data: Value =
        serde_json::from_str(&content).map_err(|e| format!("invalid JSON in {path:?}: {e}"))?;
    Ok(verify_av_integrity(&data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn integrity_ok_when_digest_matches() {
        let data = json!({
            "schema": "av/component/v1",
            "name": "test",
            "type": "transport",
        });
        // Remove no digest field; compute digest of canonical form.
        let canonical = canonical_json(&data);
        let real_digest = format!("sha256:{}", digest_bytes(&canonical));
        let mut data2 = data;
        if let Value::Object(ref mut m) = data2 {
            m.insert("digest".to_string(), json!(real_digest));
        }
        assert_eq!(verify_av_integrity(&data2), TransportVerdict::IntegrityOk);
    }

    #[test]
    fn integrity_broken_when_digest_mismatch() {
        let data = json!({
            "schema": "av/component/v1",
            "name": "test",
            "type": "transport",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        });
        assert_eq!(
            verify_av_integrity(&data),
            TransportVerdict::IntegrityBroken
        );
    }

    #[test]
    fn integrity_broken_when_digest_missing() {
        let data = json!({
            "schema": "av/component/v1",
            "name": "test",
            "type": "transport",
        });
        assert_eq!(
            verify_av_integrity(&data),
            TransportVerdict::IntegrityBroken
        );
    }

    #[test]
    fn digest_bytes_is_deterministic() {
        let b = b"hello transport";
        assert_eq!(digest_bytes(b), digest_bytes(b));
    }
}
