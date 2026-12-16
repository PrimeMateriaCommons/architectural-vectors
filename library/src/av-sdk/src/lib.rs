pub mod interval;
pub mod kuramoto;

use chrono::Utc;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Minimal `.av` contract schema for the receipt-layer SDK MVP.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AvContract {
    pub schema: String,
    pub name: String,
    pub version: String,
    pub statement: String,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// Content-addressed, Ed25519-signed receipt produced by the typewriter renderer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AvReceipt {
    pub schema: String,
    pub contract_name: String,
    pub contract_digest: String,
    pub rendered_sha256: String,
    pub public_key_hex: String,
    pub signature_hex: String,
    pub timestamp_utc: String,
}

/// Compute lowercase hex SHA-256 of arbitrary bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Deterministically render an `AvContract` into canonical UTF-8 bytes.
pub fn render_contract(contract: &AvContract) -> Result<Vec<u8>, String> {
    let mut out = serde_json::to_vec_pretty(contract)
        .map_err(|e| format!("Failed to serialize contract: {e}"))?;
    out.push(b'\n');
    Ok(out)
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Deterministically render an `AvContract` into a self-contained HTML5 web artifact.
pub fn render_web(contract: &AvContract) -> Vec<u8> {
    let mut meta_rows = String::new();
    for (k, v) in &contract.metadata {
        meta_rows.push_str(&format!(
            "      <tr><th>{}</th><td>{}</td></tr>\n",
            escape_html(k),
            escape_html(v)
        ));
    }
    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <title>{name} ({version})</title>\n  <style>body{{font-family:system-ui,sans-serif;max-width:48rem;margin:2rem auto;padding:0 1rem;}}table{{border-collapse:collapse;width:100%;}}th,td{{border:1px solid #ccc;padding:.4rem .6rem;text-align:left;}}</style>\n</head>\n<body>\n  <h1>{name}</h1>\n  <p><strong>Schema:</strong> {schema} | <strong>Version:</strong> {version}</p>\n  <p>{statement}</p>\n  <table>\n    <tbody>\n{meta_rows}    </tbody>\n  </table>\n</body>\n</html>\n",
        name = escape_html(&contract.name),
        version = escape_html(&contract.version),
        schema = escape_html(&contract.schema),
        statement = escape_html(&contract.statement),
        meta_rows = meta_rows,
    );
    html.into_bytes()
}

fn signing_payload(contract_digest: &str, rendered_sha256: &str) -> Vec<u8> {
    format!("{}:{}", contract_digest, rendered_sha256).into_bytes()
}

/// Sign a rendered artifact and its source contract into an `AvReceipt`.
pub fn sign_receipt(
    contract: &AvContract,
    rendered_bytes: &[u8],
    signing_key: &SigningKey,
) -> Result<AvReceipt, String> {
    let contract_bytes = serde_json::to_vec(contract)
        .map_err(|e| format!("Failed to serialize contract: {e}"))?;
    let contract_digest = format!("sha256:{}", sha256_hex(&contract_bytes));
    let rendered_sha256 = format!("sha256:{}", sha256_hex(rendered_bytes));

    let payload = signing_payload(&contract_digest, &rendered_sha256);
    let signature = signing_key.sign(&payload);

    Ok(AvReceipt {
        schema: "av/receipt/v1".to_string(),
        contract_name: contract.name.clone(),
        contract_digest,
        rendered_sha256,
        public_key_hex: hex::encode(signing_key.verifying_key().to_bytes()),
        signature_hex: hex::encode(signature.to_bytes()),
        timestamp_utc: Utc::now().to_rfc3339(),
    })
}

/// Verify that `rendered_bytes` matches `receipt.rendered_sha256` and the Ed25519 signature is valid.
pub fn verify_receipt(rendered_bytes: &[u8], receipt: &AvReceipt) -> Result<(), String> {
    let actual_hash = format!("sha256:{}", sha256_hex(rendered_bytes));
    if actual_hash != receipt.rendered_sha256 {
        return Err(format!(
            "Rendered hash mismatch: expected {}, got {}",
            receipt.rendered_sha256, actual_hash
        ));
    }

    let pk_bytes: [u8; 32] = hex::decode(&receipt.public_key_hex)
        .map_err(|e| format!("Invalid public_key_hex: {e}"))?
        .try_into()
        .map_err(|_| "public_key_hex must be 32 bytes".to_string())?;
    let verifying_key = VerifyingKey::from_bytes(&pk_bytes)
        .map_err(|e| format!("Invalid Ed25519 public key: {e}"))?;

    let sig_bytes: [u8; 64] = hex::decode(&receipt.signature_hex)
        .map_err(|e| format!("Invalid signature_hex: {e}"))?
        .try_into()
        .map_err(|_| "signature_hex must be 64 bytes".to_string())?;
    let signature = Signature::from_bytes(&sig_bytes);

    let payload = signing_payload(&receipt.contract_digest, &receipt.rendered_sha256);
    verifying_key
        .verify(&payload, &signature)
        .map_err(|e| format!("Signature verification failed: {e}"))
}

/// Verify `rendered_bytes` against `receipt` AND assert the signer's public key matches `pinned_public_key_hex`.
pub fn verify_receipt_pinned(
    rendered_bytes: &[u8],
    receipt: &AvReceipt,
    pinned_public_key_hex: &str,
) -> Result<(), String> {
    if receipt.public_key_hex != pinned_public_key_hex {
        return Err(format!(
            "Untrusted signing key: expected pinned {}, got {}",
            pinned_public_key_hex, receipt.public_key_hex
        ));
    }
    verify_receipt(rendered_bytes, receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::OsRng;

    fn sample_contract() -> AvContract {
        let mut metadata = BTreeMap::new();
        metadata.insert("author".to_string(), "prime-forge".to_string());
        AvContract {
            schema: "av/contract/v1".to_string(),
            name: "example-mvp".to_string(),
            version: "0.1.0".to_string(),
            statement: "Receipt-layer MVP".to_string(),
            metadata,
        }
    }

    #[test]
    fn test_render_is_deterministic() {
        let c = sample_contract();
        let r1 = render_contract(&c).unwrap();
        let r2 = render_contract(&c).unwrap();
        assert_eq!(r1, r2);
    }

    #[test]
    fn test_sign_and_verify_receipt() {
        let c = sample_contract();
        let rendered = render_contract(&c).unwrap();
        let key = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &rendered, &key).unwrap();
        verify_receipt(&rendered, &receipt).expect("valid receipt should verify");
    }

    #[test]
    fn test_tampered_rendered_bytes_rejected() {
        let c = sample_contract();
        let mut rendered = render_contract(&c).unwrap();
        let key = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &rendered, &key).unwrap();
        rendered[0] ^= 0xff;
        let err = verify_receipt(&rendered, &receipt).unwrap_err();
        assert!(err.contains("Rendered hash mismatch"));
    }

    #[test]
    fn test_tampered_signature_rejected() {
        let c = sample_contract();
        let rendered = render_contract(&c).unwrap();
        let key = SigningKey::generate(&mut OsRng);
        let mut receipt = sign_receipt(&c, &rendered, &key).unwrap();
        let mut sig = hex::decode(&receipt.signature_hex).unwrap();
        sig[0] ^= 0xff;
        receipt.signature_hex = hex::encode(sig);
        let err = verify_receipt(&rendered, &receipt).unwrap_err();
        assert!(err.contains("Signature verification failed"));
    }

    #[test]
    fn test_render_cross_syntax_key_order_invariant() {
        let json_a = r#"{
            "schema": "av/contract/v1",
            "name": "example-mvp",
            "version": "0.1.0",
            "statement": "Receipt-layer MVP",
            "metadata": { "author": "prime-forge", "layer": "receipt" }
        }"#;
        let json_b = r#"{
            "metadata": { "layer": "receipt", "author": "prime-forge" },
            "statement": "Receipt-layer MVP",
            "version": "0.1.0",
            "name": "example-mvp",
            "schema": "av/contract/v1"
        }"#;
        let ca: AvContract = serde_json::from_str(json_a).unwrap();
        let cb: AvContract = serde_json::from_str(json_b).unwrap();
        let ra = render_contract(&ca).unwrap();
        let rb = render_contract(&cb).unwrap();
        assert_eq!(ra, rb);
        assert_eq!(sha256_hex(&ra), sha256_hex(&rb));
    }

    #[test]
    fn test_pinned_key_rejection() {
        let c = sample_contract();
        let rendered = render_contract(&c).unwrap();
        let key_a = SigningKey::generate(&mut OsRng);
        let key_b = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &rendered, &key_a).unwrap();
        let pinned_b = hex::encode(key_b.verifying_key().to_bytes());
        let err = verify_receipt_pinned(&rendered, &receipt, &pinned_b).unwrap_err();
        assert!(err.contains("Untrusted signing key"));
    }

    #[test]
    fn test_render_web_is_deterministic_and_verifiable() {
        let c = sample_contract();
        let h1 = render_web(&c);
        let h2 = render_web(&c);
        assert_eq!(h1, h2);
        let html_str = std::str::from_utf8(&h1).expect("valid utf-8 html");
        assert!(html_str.contains("<!DOCTYPE html>"));
        assert!(html_str.contains("example-mvp"));

        let key = SigningKey::generate(&mut OsRng);
        let pinned = hex::encode(key.verifying_key().to_bytes());
        let receipt = sign_receipt(&c, &h1, &key).unwrap();
        verify_receipt_pinned(&h1, &receipt, &pinned).expect("web artifact receipt should verify");
    }

    #[test]
    fn test_second_contract_generalizes() {
        let raw = include_str!("../../../../contracts/example-web-app.av");
        let c: AvContract = serde_json::from_str(raw).expect("parse example-web-app.av");
        let rendered = render_contract(&c).unwrap();
        let web = render_web(&c);
        let html = std::str::from_utf8(&web).expect("valid utf-8 html");
        assert!(html.contains(&c.name));
        assert!(html.contains(&c.version));
        assert!(html.contains(&c.schema));
        assert!(html.contains(&c.statement));
        for (k, v) in &c.metadata {
            assert!(html.contains(k), "missing metadata key {}", k);
            assert!(html.contains(v), "missing metadata value {}", v);
        }
        let key = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &web, &key).unwrap();
        assert_eq!(receipt.rendered_sha256, format!("sha256:{}", sha256_hex(&web)));
        verify_receipt(&web, &receipt).expect("second contract web artifact should verify");
        assert!(!rendered.is_empty());
    }

    #[test]
    fn test_render_web_xss_escaping() {
        let mut c = sample_contract();
        c.statement = "\"><script>alert(1)</script> &lt;".to_string();
        c.metadata.insert(
            "hostile_key".to_string(),
            "\"><script>alert(2)</script>".to_string(),
        );
        let web = render_web(&c);
        let html = std::str::from_utf8(&web).expect("valid utf-8 html");
        assert!(!html.contains("<script>alert(1)</script>"));
        assert!(!html.contains("<script>alert(2)</script>"));
        assert!(html.contains("&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt; &amp;lt;"));
        assert!(html.contains("&quot;&gt;&lt;script&gt;alert(2)&lt;/script&gt;"));
    }

    #[test]
    fn test_render_web_fields_only_in_text_content() {
        let mut c = sample_contract();
        let marker = "AV_SENTINEL_MARKER";
        c.name = marker.to_string();
        c.statement = marker.to_string();
        c.metadata.insert(marker.to_string(), marker.to_string());
        let web = render_web(&c);
        let html = std::str::from_utf8(&web).expect("valid utf-8 html");
        assert!(!html.to_ascii_lowercase().contains("<script"), "render_web must emit no <script> blocks");
        let mut search_from = 0;
        let mut count = 0;
        while let Some(pos) = html[search_from..].find(marker) {
            let abs = search_from + pos;
            let before = &html[..abs];
            let last_lt = before.rfind('<').unwrap_or(0);
            let last_gt = before.rfind('>').unwrap_or(0);
            assert!(
                last_gt >= last_lt,
                "Sentinel at {} appears inside an HTML tag/attribute",
                abs
            );
            count += 1;
            search_from = abs + marker.len();
        }
        assert!(count >= 4, "Expected sentinel in name, statement, and metadata");
    }
}
