use av_sdk::{render_contract, render_web, sign_receipt, verify_receipt, AvContract, AvReceipt};
use sha2::{Digest, Sha256};
use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn usage() -> ! {
    eprintln!(
        "Usage:\n  av-sdk keygen <key.hex>\n  av-sdk render <contract.av> <out.rendered>\n  av-sdk sign <contract.av> <rendered> <key.hex> <receipt.json>\n  av-sdk verify <rendered> <receipt.json>\n  av-sdk web <contract.av> <out_dir> [key.hex]\n  av-sdk check --file <contract.av> [--json]"
    );
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
    }

    match args[1].as_str() {
        "keygen" => {
            if args.len() != 3 {
                usage();
            }
            let key = SigningKey::generate(&mut OsRng);
            fs::write(&args[2], hex::encode(key.to_bytes())).expect("write key");
            println!("Wrote signing key to {}", args[2]);
        }
        "render" => {
            if args.len() != 4 {
                usage();
            }
            let raw = fs::read_to_string(&args[2]).expect("read contract");
            let contract: AvContract = serde_json::from_str(&raw).expect("parse contract");
            let rendered = render_contract(&contract).expect("render contract");
            fs::write(&args[3], rendered).expect("write rendered");
            println!("Rendered {} -> {}", args[2], args[3]);
        }
        "sign" => {
            if args.len() != 6 {
                usage();
            }
            let raw = fs::read_to_string(&args[2]).expect("read contract");
            let contract: AvContract = serde_json::from_str(&raw).expect("parse contract");
            let rendered = fs::read(&args[3]).expect("read rendered");
            let key_hex = fs::read_to_string(&args[4]).expect("read key");
            let key_bytes: [u8; 32] = hex::decode(key_hex.trim())
                .expect("decode key hex")
                .try_into()
                .expect("32-byte key");
            let key = SigningKey::from_bytes(&key_bytes);
            let receipt = sign_receipt(&contract, &rendered, &key, None).expect("sign receipt");
            fs::write(&args[5], serde_json::to_string_pretty(&receipt).unwrap())
                .expect("write receipt");
            println!("Signed receipt -> {}", args[5]);
        }
        "verify" => {
            if args.len() != 4 {
                usage();
            }
            let rendered = fs::read(&args[2]).expect("read rendered");
            let receipt_raw = fs::read_to_string(&args[3]).expect("read receipt");
            let receipt: AvReceipt = serde_json::from_str(&receipt_raw).expect("parse receipt");
            match verify_receipt(&rendered, &receipt) {
                Ok(()) => println!("VERIFIED: {} ({})", receipt.contract_name, receipt.rendered_sha256),
                Err(e) => {
                    eprintln!("FAILED: {}", e);
                    process::exit(1);
                }
            }
        }
        "web" => {
            if args.len() != 4 && args.len() != 5 && args.len() != 6 {
                usage();
            }

            let raw = fs::read_to_string(&args[2]).expect("read contract");
            let contract: AvContract = serde_json::from_str(&raw).expect("parse contract");
            let mut declassify_reason: Option<String> = None;
            let key_idx: usize;
            if args.len() == 6 && args[4].starts_with("--declassify-transmission=") {
                declassify_reason = Some(args[4][26..].to_string());
                key_idx = 5;
            } else if args.len() == 5 && args[4].starts_with("--declassify-transmission=") {
                declassify_reason = Some(args[4][26..].to_string());
                key_idx = 4;
            } else {
                key_idx = 4;
            }

            // F3 gate: transmission authorization check at the web output boundary.
            // Uses the shared `transmission_authorized` check so MCP, federation,
            // and export boundaries can reuse the same decision.
            match av_sdk::transmission_authorized(&contract, declassify_reason.as_deref()) {
                Ok(()) => {
                    if declassify_reason.is_some() {
                        eprintln!(
                            "[F3] DECLASSIFIED: contract '{}' transmission={} \
                             declassify-reason='{}' — web artifact produced by authorized act",
                            contract.name, contract.transmission,
                            declassify_reason.as_deref().unwrap_or("")
                        );
                    }
                }
                Err(av_sdk::TransmissionGateError::NotAuthorized {
                    contract_name,
                    label,
                }) => {
                    eprintln!(
                        "[F3] TRANSMISSION_NOT_AUTHORIZED: contract '{}' \
                         transmission={} — refusing to produce web artifact. \
                         Use --declassify-transmission=<reason> to authorize this boundary crossing.",
                        contract_name, label
                    );
                    process::exit(1);
                }
            }

            let html = render_web(&contract);
            let out_dir = Path::new(&args[3]);
            fs::create_dir_all(out_dir).expect("create out_dir");
            let html_path = out_dir.join("index.html");
            fs::write(&html_path, &html).expect("write index.html");
            println!("Generated web artifact -> {}", html_path.display());

            // Sign only when transmission is authorized (or declassified).
            if args.len() >= key_idx + 1 {
                let key_hex = fs::read_to_string(&args[key_idx]).expect("read key");
                let key_bytes: [u8; 32] = hex::decode(key_hex.trim())
                    .expect("decode key hex")
                    .try_into()
                    .expect("32-byte key");
                let key = SigningKey::from_bytes(&key_bytes);
                let receipt = sign_receipt(
                    &contract,
                    &html,
                    &key,
                    declassify_reason.as_deref(),
                )
                .expect("sign web artifact");
                let receipt_path = out_dir.join("receipt.json");
                fs::write(&receipt_path, serde_json::to_string_pretty(&receipt).unwrap())
                    .expect("write receipt.json");
                println!("Signed web receipt -> {}", receipt_path.display());
            } else {
                println!("Web artifact produced without receipt (no signing key provided).");
            }
        }
        "check" => {
            let mut file_path: Option<String> = None;
            let mut json_mode = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--json" => {
                        json_mode = true;
                        i += 1;
                    }
                    "--file" => {
                        if i + 1 >= args.len() {
                            usage();
                        }
                        file_path = Some(args[i + 1].clone());
                        i += 2;
                    }
                    other if !other.starts_with('-') && file_path.is_none() => {
                        file_path = Some(other.to_string());
                        i += 1;
                    }
                    _ => usage(),
                }
            }
            let path = match file_path {
                Some(p) => p,
                None => usage(),
            };
            let raw = match fs::read_to_string(&path) {
                Ok(s) => s,
                Err(e) => {
                    if json_mode {
                        println!("{}", serde_json::json!({ "error": format!("read failed: {}", e) }));
                    } else {
                        eprintln!("ERROR: read failed: {}", e);
                    }
                    process::exit(2);
                }
            };
            let val: serde_json::Value = match serde_json::from_str(&raw) {
                Ok(v) => v,
                Err(e) => {
                    if json_mode {
                        println!("{}", serde_json::json!({ "error": format!("parse failed: {}", e) }));
                    } else {
                        eprintln!("ERROR: parse failed: {}", e);
                    }
                    process::exit(2);
                }
            };
            let claim_id = val
                .get("contract_id")
                .or_else(|| val.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let claim_level = match val.get("claim_level").and_then(|v| v.as_str()) {
                Some(cl) if cl == "universal" || cl == "instance" => cl.to_string(),
                _ => {
                    if json_mode {
                        println!("{}", serde_json::json!({ "error": "MISSING_CLAIM_LEVEL" }));
                    } else {
                        eprintln!("ERROR: MISSING_CLAIM_LEVEL");
                    }
                    process::exit(2);
                }
            };
            let mut hasher = Sha256::new();
            hasher.update(raw.as_bytes());
            let claim_kappa = format!("sha256:{}", hex::encode(hasher.finalize()));
            let mut th = Sha256::new();
            th.update(b"{\"axioms\":[],\"definitions\":[],\"kernel_version\":\"lean4-pending\"}");
            let theory_kappa = format!("sha256:{}", hex::encode(th.finalize()));
            let verdict = serde_json::json!({
                "claim_id": claim_id,
                "claim_level": claim_level,
                "claim_kappa": claim_kappa,
                "theory_kappa": theory_kappa,
                "cone_state": "unattempted",
                "parameter": "workflow",
                "method": "lean4-kernel",
                "chain_verdict": "NOT_EVALUATED"
            });
            if json_mode {
                println!("{}", verdict);
            } else {
                println!("{} -> cone_state=unattempted parameter=workflow method=lean4-kernel", claim_id);
            }
            process::exit(1);
        }
        _ => usage(),
    }
}
