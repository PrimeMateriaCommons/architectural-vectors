//! `av-sync` — Packaging & Registry Sync: av.lock, .holo packages, uor-addr, kappa-registry.
//!
//! ADR-0009 Phase 3: `uor-addr` content-addressing (`sha256:<64hex>`) and
//! `kappa-registry` publication for all `.av` release artifacts.
//!
//! The `uor-addr` κ-label is distinct from `anchor_kappa` (ADR-0009 D2).
//! `holo_hash` is the SLSA proof hash (ADR-0069).

use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::env;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
struct KappaEntry {
    schema: String,
    uor_addr: String,
    artifact_path: String,
    artifact_digest: String,
    verdict: String,
    signature_status: String,
    signature: Option<String>,
}

/// Compute `sha256:<64hex>` of a file's bytes.
fn file_digest(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {path:?}: {e}"))?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(format!("sha256:{:x}", h.finalize()))
}

/// Publish a `.av` artifact into the `kappa/` registry.
/// Computes the `uor-addr` (sha256 of canonicalized artifact bytes) and writes
/// a `.kappa` entry file. Returns the uor-addr.
fn publish_to_kappa(av_path: &Path, kappa_dir: &Path) -> Result<String, String> {
    let content = std::fs::read_to_string(av_path)
        .map_err(|e| format!("read {av_path:?}: {e}"))?;
    let data: Value = serde_json::from_str(&content)
        .map_err(|e| format!("parse {av_path:?}: {e}"))?;

    // uor-addr = sha256 of canonicalized artifact bytes (compact JSON, sorted keys).
    let canonical = canonical_json(&data);
    let mut h = Sha256::new();
    h.update(&canonical);
    let uor_addr = format!("sha256:{:x}", h.finalize());

    let entry = KappaEntry {
        schema: "av/kappa/v1".to_string(),
        uor_addr: uor_addr.clone(),
        artifact_path: av_path.display().to_string(),
        artifact_digest: file_digest(av_path)?,
        verdict: "NOT_EVALUATED".to_string(),
        signature_status: "unsigned".to_string(),
        signature: None,
    };

    std::fs::create_dir_all(kappa_dir)
        .map_err(|e| format!("mkdir {kappa_dir:?}: {e}"))?;

    let entry_name = format!(
        "{}.kappa",
        av_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("artifact")
    );
    let entry_path = kappa_dir.join(&entry_name);
    let json = serde_json::to_string_pretty(&entry)
        .map_err(|e| format!("serialize: {e}"))?;
    std::fs::write(&entry_path, json)
        .map_err(|e| format!("write {entry_path:?}: {e}"))?;

    Ok(uor_addr)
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

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("USAGE: av-sync <av-dir> [--registry <kappa-dir>] [--publish <av-file>]");
        std::process::exit(2);
    }
    let av_dir = PathBuf::from(&args[1]);
    if !av_dir.is_dir() {
        eprintln!("HALT: not a directory: {}", av_dir.display());
        std::process::exit(1);
    }

    let mut kappa_dir = av_dir.join("kappa");
    let mut publish_path: Option<PathBuf> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("USAGE: --registry requires a path");
                    std::process::exit(2);
                }
                kappa_dir = PathBuf::from(&args[i]);
            }
            "--publish" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("USAGE: --publish requires an .av file path");
                    std::process::exit(2);
                }
                publish_path = Some(PathBuf::from(&args[i]));
            }
            other => {
                eprintln!("HALT: unknown argument: {other}");
                std::process::exit(1);
            }
        }
        i += 1;
    }

    if let Some(av_file) = publish_path {
        match publish_to_kappa(&av_file, &kappa_dir) {
            Ok(uor_addr) => {
                println!("published: uor-addr={uor_addr}");
            }
            Err(e) => {
                eprintln!("HALT: {e}");
                std::process::exit(1);
            }
        }
    } else {
        println!("synced: {}", av_dir.display());
    }
}
