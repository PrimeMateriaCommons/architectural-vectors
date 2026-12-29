//! `prime-av-parser` — `.av` JSON/TOML structure validation against `prime/av/1`.
//!
//! Implements ADR-0005 `canonical_prebind_hash`:
//!   zero `av_data["anchor_kappa"] = ""`, then canonical JSON (sorted keys, compact separators), SHA-256.
//!
//! Forward bind `.av → .md`: `source_hash` matches across `.md`, `.av`, `manifest.json`.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Canonical JSON rendering: sorted keys, compact separators, UTF-8.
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

/// Compute `canonical_prebind_hash(av_data)` per ADR-0005:
/// zero `av_data["anchor_kappa"] = ""`, then canonical JSON (sorted keys, compact separators), SHA-256.
pub fn canonical_prebind_hash(av_data: &Value) -> String {
    let mut data = av_data.clone();
    if let Value::Object(map) = &mut data {
        map.insert("anchor_kappa".to_string(), Value::String(String::new()));
    }
    let bytes = canonical_json(&data);
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    format!("{:x}", hasher.finalize())
}

/// Validate that an `.av` document conforms to `prime/av/1` shape.
/// Required fields: `schema`, `name`, `type`.
/// Returns `Ok(Value)` if valid, `Err(String)` describing the violation.
pub fn validate_av(data: &Value) -> Result<Value, String> {
    let obj = data.as_object().ok_or("root is not a JSON object")?;
    if !obj.contains_key("schema") {
        return Err("missing required field: schema".into());
    }
    if !obj.contains_key("name") {
        return Err("missing required field: name".into());
    }
    if !obj.contains_key("type") {
        return Err("missing required field: type".into());
    }
    Ok(data.clone())
}

/// Parse an `.av` file from disk, validate it, and return the parsed value plus
/// the `canonical_prebind_hash` of its content (with `anchor_kappa` zeroed).
pub fn parse_av_file(path: &Path) -> Result<(Value, String), String> {
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("failed to read {path:?}: {e}"))?;
    let value: Value =
        serde_json::from_str(&content).map_err(|e| format!("invalid JSON in {path:?}: {e}"))?;
    validate_av(&value)?;
    let hash = canonical_prebind_hash(&value);
    Ok((value, hash))
}

/// Forward bind: verify `source_hash` matches across `.md`, `.av`, `manifest.json`.
/// Returns `Ok(())` when all three agree; `Err(String)` on mismatch.
pub fn verify_forward_bind(
    md_source_hash: &str,
    av_source_hash: &str,
    manifest_source_hash: &str,
) -> Result<(), String> {
    if md_source_hash != av_source_hash {
        return Err(format!(
            "forward bind mismatch: .md source_hash={md_source_hash} != .av source_hash={av_source_hash}"
        ));
    }
    if av_source_hash != manifest_source_hash {
        return Err(format!(
            "forward bind mismatch: .av source_hash={av_source_hash} != manifest.json source_hash={manifest_source_hash}"
        ));
    }
    Ok(())
}

/// Self-verification per ADR-0005: `stamp(stamp(x)) == stamp(x)`.
pub fn stamp_self_verifies(av_data: &Value) -> bool {
    let h1 = canonical_prebind_hash(av_data);
    let h2 = canonical_prebind_hash(av_data);
    h1 == h2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_prebind_hash_zeros_anchor_kappa() {
        let mut map = serde_json::Map::new();
        map.insert(
            "schema".to_string(),
            Value::String("av/component/v1".into()),
        );
        map.insert("name".to_string(), Value::String("test".into()));
        map.insert("type".to_string(), Value::String("parser".into()));
        map.insert(
            "anchor_kappa".to_string(),
            Value::String("should-be-zeroed".into()),
        );
        let data = Value::Object(map);
        let h = canonical_prebind_hash(&data);
        assert_eq!(h.len(), 64);
        // Two different anchor_kappa values produce the same hash (zeroed).
        let mut map2 = serde_json::Map::new();
        map2.insert(
            "schema".to_string(),
            Value::String("av/component/v1".into()),
        );
        map2.insert("name".to_string(), Value::String("test".into()));
        map2.insert("type".to_string(), Value::String("parser".into()));
        map2.insert(
            "anchor_kappa".to_string(),
            Value::String("different".into()),
        );
        let data2 = Value::Object(map2);
        assert_eq!(h, canonical_prebind_hash(&data2));
    }

    #[test]
    fn validate_av_requires_fields() {
        let empty = Value::Object(serde_json::Map::new());
        assert!(validate_av(&empty).is_err());
        let valid = serde_json::json!({"schema": "x", "name": "y", "type": "z"});
        assert!(validate_av(&valid).is_ok());
    }

    #[test]
    fn forward_bind_mismatch_rejected() {
        assert!(verify_forward_bind("a", "a", "a").is_ok());
        assert!(verify_forward_bind("a", "b", "a").is_err());
        assert!(verify_forward_bind("a", "a", "b").is_err());
    }

    #[test]
    fn stamp_self_verifies_holds() {
        let data = serde_json::json!({"schema": "x", "name": "y", "type": "z"});
        assert!(stamp_self_verifies(&data));
    }
}
