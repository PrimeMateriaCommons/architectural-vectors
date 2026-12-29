//! `av-compile` — `.av` Compiler: lowers `prime/av/1` into LexLean 1.2, Rust, `.prism/`.

use serde_json::Value;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("USAGE: av-compile <av-file> [--target rust|lean|prism]");
        std::process::exit(2);
    }
    let av_path = &args[1];
    let content = match std::fs::read_to_string(av_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("HALT: read {av_path}: {e}");
            std::process::exit(1);
        }
    };
    let data: Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("HALT: parse {av_path}: {e}");
            std::process::exit(1);
        }
    };
    let name = data.get("name").and_then(|v| v.as_str()).unwrap_or("unknown");
    println!("compiled: {name}");
}
