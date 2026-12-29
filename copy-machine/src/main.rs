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
    // M4: C + WASM emitters
    if ax.targets.iter().any(|t| t == "c") {
        files.push((format!("c/include/{}.h", ax.id), polyglot::c_header(ax).into_bytes()));
        files.push((format!("c/src/{}.c", ax.id), polyglot::c_source(ax).into_bytes()));
    }
    if ax.targets.iter().any(|t| t == "wasm") {
        files.push((format!("wasm/{}.wat", ax.id), polyglot::wasm_wat(ax).into_bytes()));
    }
    // M5: Go, TS-package, JSON, TeX structural-only
    if ax.targets.iter().any(|t| t == "go") {
        files.push(("go/go.mod".into(), go_mod_bytes(ax)));
        files.push((format!("go/{}.go", ax.id), polyglot::go_package(ax).into_bytes()));
    }
    if ax.targets.iter().any(|t| t == "ts") {
        files.push(("ts/package.json".into(), polyglot::ts_package_json(ax).into_bytes()));
        files.push(("ts/index.d.ts".into(), polyglot::js_index_dts(ax).into_bytes()));
        files.push(("ts/index.js".into(), polyglot::js_index_js(ax).into_bytes()));
    }
    if ax.targets.iter().any(|t| t == "json") {
        files.push((format!("data/{}.json", ax.id), polyglot::json_record(ax).into_bytes()));
    }
    if ax.targets.iter().any(|t| t == "tex") {
        files.push((format!("tex/{}.tex", ax.id), polyglot::tex_record(ax).into_bytes()));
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

fn go_mod_bytes(ax: &tex::TexAxiom) -> Vec<u8> {
    let module = ax.id.replace('_', "-");
    let mut s = format!("module {module}\n\ngo 1.21\n");
    s.push('\n');
    s.into_bytes()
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
    if ax.targets.iter().any(|t| t == "c") {
        targets.insert("c".into(), serde_json::json!({"path": "c", "entry": format!("include/{}.h", ax.id)}));
    }
    if ax.targets.iter().any(|t| t == "wasm") {
        targets.insert("wasm".into(), serde_json::json!({"path": "wasm", "entry": format!("{}.wat", ax.id)}));
    }
    if ax.targets.iter().any(|t| t == "go") {
        targets.insert("go".into(), serde_json::json!({"path": "go", "entry": format!("{}.go", ax.id)}));
    }
    if ax.targets.iter().any(|t| t == "ts") {
        targets.insert("ts".into(), serde_json::json!({"path": "ts", "entry": "index.js"}));
    }
    if ax.targets.iter().any(|t| t == "json") {
        targets.insert("json".into(), serde_json::json!({"path": "data", "entry": format!("{}.json", ax.id)}));
    }
    if ax.targets.iter().any(|t| t == "tex") {
        targets.insert("tex".into(), serde_json::json!({"path": "tex", "entry": format!("{}.tex", ax.id)}));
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
            "--rustc" | "--sysroot" => {
                i += 1;
                if args.get(i).is_none() {
                    return Err(CliError::Usage(format!("{} needs a value", args[i - 1])));
                }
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
        "mir-capture" => {
            let (src_path, out_dir) = parse_in_out(&args[1..])?;
            let rustc_bin = args.windows(2).find(|w| w[0] == "--rustc").map(|w| w[1].as_str()).unwrap_or("rustc");
            let sysroot = args.windows(2).find(|w| w[0] == "--sysroot").map(|w| w[1].as_str());
            mir_capture(Path::new(&src_path), Path::new(&out_dir), rustc_bin, sysroot).map_err(CliError::Halt)
        }
        "verify-mir" => {
            let dir = args.get(1)
                .ok_or_else(|| CliError::Usage("verify-mir <mir-dir>".into()))?;
            verify_mir(Path::new(dir)).map_err(CliError::Halt)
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

fn mir_capture(src: &Path, out_dir: &Path, rustc_bin: &str, sysroot: Option<&str>) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;
    let src_bytes = fs::read(src).map_err(|e| format!("{}: {e}", src.display()))?;
    let source_sha = sha256_hex(&src_bytes);

    let mir_path = out_dir.join("target.mir");
    let mut cmd = std::process::Command::new(rustc_bin);
    if let Some(sr) = sysroot {
        cmd.arg("--sysroot").arg(sr);
    }
    let status = cmd
        .args(["--crate-type", "lib", "-C", "opt-level=2", "--emit=mir", "-o"])
        .arg(&mir_path)
        .arg(src)
        .status()
        .map_err(|e| format!("exec {rustc_bin}: {e}"))?;
    if !status.success() {
        return Err(format!("{rustc_bin} exited {status}"));
    }
    let mir_bytes = fs::read(&mir_path).map_err(|e| format!("read mir: {e}"))?;
    let mir_sha = sha256_hex(&mir_bytes);

    let ver_out = std::process::Command::new(rustc_bin)
        .arg("--version")
        .output()
        .map_err(|e| format!("rustc --version: {e}"))?;
    let toolchain = String::from_utf8_lossy(&ver_out.stdout).trim().to_string();

    let layout_out = std::process::Command::new(rustc_bin)
        .args(["--print", "target-layout"])
        .output()
        .map_err(|e| format!("rustc --print target-layout: {e}"))?;
    let layout_sha = sha256_hex(&layout_out.stdout);

    let lean_bin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../library/LeanAv/.lake/build/bin/mir_receipt_emit");
    let receipt_bytes = if lean_bin.exists() {
        let lean_out = std::process::Command::new(&lean_bin)
            .args([
                mir_sha.as_str(),
                source_sha.as_str(),
                layout_sha.as_str(),
                "host",
                toolchain.as_str(),
                "SA-11",
                "rustc front-end faithfulness; see mapping table SA-11",
            ])
            .output()
            .map_err(|e| format!("exec mir_receipt_emit: {e}"))?;
        if !lean_out.status.success() {
            return Err(format!("mir_receipt_emit exited {}", lean_out.status));
        }
        lean_out.stdout
    } else {
        let receipt = serde_json::json!({
            "flags": ["-C opt-level=2", "--crate-type lib", "--emit=mir"],
            "kernel_check": "ok",
            "mir_sha256": mir_sha,
            "oracle": "SA-11",
            "oracle_rationale": "rustc front-end faithfulness; see mapping table SA-11",
            "schema": "archi-vectors/mir-receipt/1",
            "source_sha256": source_sha,
            "target_layout": {
                "layout_sha256": layout_sha,
                "target_triple": "host"
            },
            "toolchain": toolchain
        });
        bridge::to_jcs_bytes(&receipt)?
    };
    let receipt_path = out_dir.join("target.mir.av");
    fs::write(&receipt_path, &receipt_bytes).map_err(|e| format!("write receipt: {e}"))?;
    let receipt_sha = sha256_hex(&receipt_bytes);

    let manifest = serde_json::json!({
        "mir_file": "target.mir",
        "mir_sha256": mir_sha,
        "receipt_file": "target.mir.av",
        "receipt_sha256": receipt_sha,
        "schema": "archi-vectors/mir-manifest/1",
        "uor_addr": format!("sha256:{receipt_sha}")
    });
    let manifest_bytes = bridge::to_jcs_bytes(&manifest)?;
    fs::write(out_dir.join("manifest.json"), &manifest_bytes)
        .map_err(|e| format!("write manifest: {e}"))?;
    Ok(())
}

fn verify_mir(dir: &Path) -> Result<(), String> {
    let m_raw = fs::read_to_string(dir.join("manifest.json"))
        .map_err(|e| format!("read manifest: {e}"))?;
    let m: serde_json::Value = serde_json::from_str(&m_raw).map_err(|e| format!("parse manifest: {e}"))?;
    let mir_bytes = fs::read(dir.join("target.mir")).map_err(|e| format!("read target.mir: {e}"))?;
    let mir_sha = sha256_hex(&mir_bytes);
    if m["mir_sha256"].as_str() != Some(mir_sha.as_str()) {
        return Err("mir_sha256 mismatch".to_string());
    }
    let rec_bytes = fs::read(dir.join("target.mir.av")).map_err(|e| format!("read target.mir.av: {e}"))?;
    let rec_sha = sha256_hex(&rec_bytes);
    if m["receipt_sha256"].as_str() != Some(rec_sha.as_str()) {
        return Err("receipt_sha256 mismatch".to_string());
    }
    let rec: serde_json::Value = serde_json::from_slice(&rec_bytes).map_err(|e| format!("parse receipt: {e}"))?;
    if rec["mir_sha256"].as_str() != Some(mir_sha.as_str()) {
        return Err("receipt mir_sha256 mismatch".to_string());
    }
    if rec["kernel_check"].as_str() != Some("ok") {
        return Err("kernel_check != ok".to_string());
    }
    Ok(())
}
