mod bridge;
mod polyglot;
mod tex;

use std::fs;
use std::path::{Path, PathBuf};
use sha2::{Digest, Sha256};

#[derive(Debug)]
enum CliError { Usage(String), Halt(String) }

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex_encode(&h.finalize())
}

fn emit_polyglot(ax: &tex::TexAxiom, out_root: &Path) -> Result<(), String> {
    let example_dir = out_root.join(&ax.id);
    fs::create_dir_all(example_dir.join(".av")).map_err(|e| format!("{}: {e}", example_dir.display()))?;

    // Stage all files in memory first; write only after all succeed (fail-closed).
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();

    files.push((".av/proposition.av".into(), tex::envelope_bytes(ax)));

    if ax.targets.iter().any(|t| t == "rust") {
        files.push(("rust/Cargo.toml".into(), polyglot::rust_cargo_toml(ax).into_bytes()));
        files.push(("rust/src/lib.rs".into(), polyglot::rust_lib_rs(ax).into_bytes()));
    }
    if ax.targets.iter().any(|t| t == "python") {
        files.push((
            format!("python/{}/__init__.py", polyglot::python_package_name(ax)),
            polyglot::python_init_py(ax).into_bytes(),
        ));
    }
    if ax.targets.iter().any(|t| t == "js") {
        files.push(("js/package.json".into(), polyglot::js_package_json(ax).into_bytes()));
        files.push(("js/index.js".into(), polyglot::js_index_js(ax).into_bytes()));
        files.push(("js/index.d.ts".into(), polyglot::js_index_dts(ax).into_bytes()));
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));

    for (rel, bytes) in &files {
        let p = example_dir.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
    }

    let manifest = build_manifest(ax, &files);
    let mpath = example_dir.join("manifest.json");
    fs::write(&mpath, &manifest).map_err(|e| format!("{}: {e}", mpath.display()))?;
    Ok(())
}

fn build_manifest(ax: &tex::TexAxiom, files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut entries = Vec::with_capacity(files.len());
    let mut av_sha = String::new();
    for (rel, bytes) in files {
        let hex = sha256_hex(bytes);
        if rel == ".av/proposition.av" { av_sha = hex.clone(); }
        entries.push(serde_json::json!({ "path": rel, "sha256": hex }));
    }
    let mut targets = serde_json::Map::new();
    if ax.targets.iter().any(|t| t == "rust") {
        targets.insert("rust".into(), serde_json::json!({"path": "rust", "entry": "src/lib.rs"}));
    }
    if ax.targets.iter().any(|t| t == "python") {
        targets.insert("python".into(), serde_json::json!({
            "path": "python",
            "entry": format!("{}/__init__.py", polyglot::python_package_name(ax)),
        }));
    }
    if ax.targets.iter().any(|t| t == "js") {
        targets.insert("js".into(), serde_json::json!({"path": "js", "entry": "index.js"}));
    }
    let manifest = serde_json::json!({
        "schema": "archi-vectors/polyglot/1",
        "example_id": ax.id,
        "av_envelope": ".av/proposition.av",
        "av_envelope_sha256": av_sha,
        "targets": serde_json::Value::Object(targets),
        "files": entries,
    });
    let mut s = serde_json::to_string(&manifest).expect("serialize manifest");
    s.push('\n');
    s.into_bytes()
}

fn verify_example(example_dir: &Path) -> Result<(), String> {
    let mbytes = fs::read(example_dir.join("manifest.json"))
        .map_err(|e| format!("{}/manifest.json: {e}", example_dir.display()))?;
    let manifest: serde_json::Value = serde_json::from_slice(&mbytes)
        .map_err(|e| format!("manifest.json: {e}"))?;
    let files = manifest["files"].as_array().ok_or_else(|| "manifest.files missing".to_string())?;
    for entry in files {
        let rel = entry["path"].as_str().ok_or_else(|| "entry.path missing".to_string())?;
        let expected = entry["sha256"].as_str().ok_or_else(|| "entry.sha256 missing".to_string())?;
        let bytes = fs::read(example_dir.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
        let actual = sha256_hex(&bytes);
        if actual != expected {
            return Err(format!("sha256 mismatch for {rel}: expected {expected}, got {actual}"));
        }
    }
    // Re-parse the .av envelope through the Phase 0 bridge validator.
    let av = fs::read(example_dir.join(".av/proposition.av"))
        .map_err(|e| format!(".av/proposition.av: {e}"))?;
    let av_str = std::str::from_utf8(&av).map_err(|e| format!("invalid utf-8 in .av: {e}"))?;
    bridge::AvProposition::parse_canonical(av_str)
        .map_err(|e| format!(".av re-parse failed: {e}"))?;
    Ok(())
}

fn parse_in_out(args: &[String]) -> Result<(String, PathBuf), CliError> {
    let mut input: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let v = args.get(i).ok_or_else(|| CliError::Usage("--out needs a value".into()))?;
                out = Some(PathBuf::from(v));
            }
            "-h" | "--help" => return Err(CliError::Usage("phase0 <input.tex> --out <dir>".into())),
            v if v.starts_with('-') => return Err(CliError::Usage(format!("unknown flag {v:?}"))),
            v => {
                if input.is_some() { return Err(CliError::Usage("multiple inputs".into())); }
                input = Some(v.to_string());
            }
        }
        i += 1;
    }
    let input = input.ok_or_else(|| CliError::Usage("missing <input.tex>".into()))?;
    let out = out.ok_or_else(|| CliError::Usage("missing --out <dir>".into()))?;
    Ok((input, out))
}

fn run(args: &[String]) -> Result<(), CliError> {
    let cmd = args.first().map(|s| s.as_str())
        .ok_or_else(|| CliError::Usage("copy-machine <phase0|verify> ...".into()))?;
    match cmd {
        "phase0" => {
            let (tex_path, out_dir) = parse_in_out(&args[1..])?;
            let src = fs::read_to_string(&tex_path)
                .map_err(|e| CliError::Halt(format!("{tex_path}: {e}")))?;
            let axioms = tex::parse_tex(&src)
                .map_err(|e| CliError::Halt(format!("{tex_path}: {e}")))?;
            for ax in &axioms {
                emit_polyglot(ax, &out_dir).map_err(CliError::Halt)?;
            }
            Ok(())
        }
        "verify" => {
            let dir = args.get(1)
                .ok_or_else(|| CliError::Usage("verify <example-dir>".into()))?;
            verify_example(Path::new(dir)).map_err(CliError::Halt)
        }
        "phase2b-coherence" => {
            let sched = args.get(1)
                .ok_or_else(|| CliError::Usage("phase2b-coherence <schedule.json>".into()))?;
            check_phase2b_coherence(Path::new(sched)).map_err(CliError::Halt)
        }
        "phase2b-eval" => {
            let sched = args.get(1)
                .ok_or_else(|| CliError::Usage("phase2b-eval <schedule.json>".into()))?;
            let out = eval_phase2b_schedule(Path::new(sched)).map_err(CliError::Halt)?;
            println!("{out}");
            Ok(())
        }
        other => Err(CliError::Usage(format!("unknown command {other:?}"))),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => std::process::exit(0),
        Err(CliError::Usage(msg)) => { eprintln!("usage: {msg}"); std::process::exit(2); }
        Err(CliError::Halt(msg))  => { eprintln!("HALT: {msg}"); std::process::exit(1); }
    }
}

fn check_phase2b_coherence(schedule_path: &Path) -> Result<(), String> {
    let raw = fs::read_to_string(schedule_path)
        .map_err(|e| format!("{}: {e}", schedule_path.display()))?;
    let v: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid schedule JSON: {e}"))?;
    let phases = v["phases"].as_array().ok_or("missing phases")?;
    let edges = v["edges"].as_array().ok_or("missing edges")?;
    if edges.is_empty() {
        return Err("edges must not be empty".to_string());
    }
    let mut vals = Vec::with_capacity(phases.len());
    for p in phases {
        vals.push(p.as_f64().ok_or("non-numeric phase")?);
    }
    let omega = v["omega"].as_array();
    let mut coherent = 0usize;
    for e in edges {
        let src = e["src"].as_u64().ok_or("missing edge.src")? as usize;
        let dst = e["dst"].as_u64().ok_or("missing edge.dst")? as usize;
        let target = e["target"].as_f64().ok_or("missing edge.target")?;
        let p_src = *vals.get(src).ok_or("edge.src out of bounds")?;
        let p_dst = *vals.get(dst).ok_or("edge.dst out of bounds")?;
        if ((p_src - p_dst).abs() - target).abs() <= 1e-6 {
            coherent += 1;
        }
        if let Some(om) = omega {
            let w_src = om.get(src).and_then(|x| x.as_i64()).unwrap_or(0);
            let w_dst = om.get(dst).and_then(|x| x.as_i64()).unwrap_or(0);
            let k = e["k"].as_i64().unwrap_or(1);
            if (w_src - w_dst).abs() >= 2 * k {
                return Err(format!("edge ({src},{dst}) unlocked: |Δω| >= 2K"));
            }
        }
    }
    let r = (coherent as f64) / (edges.len() as f64);
    if r < 0.90 {
        return Err(format!("coherence fraction {r:.4} < R_min (0.90)"));
    }
    if let (Some(&mn), Some(&mx)) = (
        vals.iter().min_by(|a, b| a.total_cmp(b)),
        vals.iter().max_by(|a, b| a.total_cmp(b)),
    ) {
        let diam = mx - mn;
        let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
        let after: Vec<f64> = vals.iter().map(|&p| p + 0.5 * (mean - p)).collect();
        let d_after = after.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - after.iter().copied().fold(f64::INFINITY, f64::min);
        let contract = if diam == 0.0 { 0.0 } else { d_after / diam };
        if contract > 0.95 {
            return Err(format!("contract_factor {contract:.4} > contract_max (0.95)"));
        }
        if diam > 0.10 {
            return Err(format!("phase diameter {diam:.4} > diam_max (0.10)"));
        }
    }
    Ok(())
}

fn eval_phase2b_schedule(schedule_path: &Path) -> Result<String, String> {
    let raw = fs::read_to_string(schedule_path)
        .map_err(|e| format!("{}: {e}", schedule_path.display()))?;
    let v: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid schedule JSON: {e}"))?;
    let phases = v["phases"].as_array().ok_or("missing phases")?;
    let edges = v["edges"].as_array().ok_or("missing edges")?;
    if edges.is_empty() {
        return Err("edges must not be empty".to_string());
    }
    let mut vals = Vec::with_capacity(phases.len());
    for p in phases {
        vals.push(p.as_f64().ok_or("non-numeric phase")?);
    }
    let omega = v["omega"].as_array();
    let mut coherent = 0usize;
    let mut locked = Vec::with_capacity(edges.len());
    for e in edges {
        let src = e["src"].as_u64().ok_or("missing edge.src")? as usize;
        let dst = e["dst"].as_u64().ok_or("missing edge.dst")? as usize;
        let target = e["target"].as_f64().ok_or("missing edge.target")?;
        let p_src = *vals.get(src).ok_or("edge.src out of bounds")?;
        let p_dst = *vals.get(dst).ok_or("edge.dst out of bounds")?;
        if ((p_src - p_dst).abs() - target).abs() <= 1e-6 {
            coherent += 1;
        }
        let w_src = omega.and_then(|om| om.get(src)).and_then(|x| x.as_i64()).unwrap_or(0);
        let w_dst = omega.and_then(|om| om.get(dst)).and_then(|x| x.as_i64()).unwrap_or(0);
        let k = e["k"].as_i64().unwrap_or(1);
        locked.push((w_src - w_dst).abs() < 2 * k);
    }
    let r = (coherent as f64) / (edges.len() as f64);
    let (diam, contract) = if let (Some(&mn), Some(&mx)) = (
        vals.iter().min_by(|a, b| a.total_cmp(b)),
        vals.iter().max_by(|a, b| a.total_cmp(b)),
    ) {
        let diam = mx - mn;
        let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
        let after: Vec<f64> = vals.iter().map(|&p| p + 0.5 * (mean - p)).collect();
        let d_after = after.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - after.iter().copied().fold(f64::INFINITY, f64::min);
        let contract = if diam == 0.0 { 0.0 } else { d_after / diam };
        (diam, contract)
    } else {
        (0.0, 0.0)
    };
    Ok(serde_json::json!({
        "coherence_fraction": r,
        "contract_factor": contract,
        "diam": diam,
        "locked": locked
    })
    .to_string())
}
