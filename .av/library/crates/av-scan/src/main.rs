//! `av-scan` — Universal OCR & Media Scanner (typewriter).
//! Normalizes any file into a deterministic `.av` envelope (`prime/av/1`).

use serde_json::json;
use sha2::{Digest, Sha256};
use std::env;
use std::path::Path;

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {path:?}: {e}"))?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(format!("{:x}", h.finalize()))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("USAGE: av-scan <file> [--output <path>]");
        std::process::exit(2);
    }
    let input = &args[1];
    match sha256_file(Path::new(input)) {
        Ok(digest) => {
            let envelope = json!({
                "schema": "prime/av/1",
                "name": input,
                "type": "scanned-artifact",
                "digest": digest,
                "verdict": "NOT_EVALUATED",
                "signature_status": "unsigned",
                "signature": null
            });
            println!("{}", serde_json::to_string_pretty(&envelope).unwrap());
        }
        Err(e) => {
            eprintln!("HALT: {e}");
            std::process::exit(1);
        }
    }
}
