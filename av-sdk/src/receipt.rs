pub use crate::{interval, kuramoto};

use chrono::Utc;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Minimal `.av` contract schema for the receipt-layer SDK MVP.
fn default_transmission() -> String {
    "local".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AvContract {
    pub schema: String,
    pub name: String,
    pub version: String,
    pub statement: String,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    #[serde(default = "default_transmission")]
    pub transmission: String,
}

impl AvContract {
    /// Returns true if this contract is authorized for transmission across a boundary.
    pub fn is_transmission_authorized(&self) -> bool {
        self.transmission == "transmission"
    }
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
    pub transmission_label: String,
    pub declassified: bool,
    pub declassified_reason: Option<String>,
    pub declassified_by: Option<String>,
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

/// Transmission gate — shared by every boundary that contracts cross.
///
/// Returns `Ok(())` when the contract is authorized to cross, or
/// `Err(TransmissionGateError)` when it requires declassification.
/// A `declassified_reason` overrides the refusal.
#[derive(Debug, PartialEq, Eq)]
pub enum TransmissionGateError {
    /// The contract's label is not `transmission`, so it cannot cross
    /// without declassification.
    NotAuthorized { contract_name: String, label: String },
}

/// Shared check used by web, MCP, federation, and any other boundary.
pub fn transmission_authorized(
    contract: &AvContract,
    declassified_reason: Option<&str>,
) -> Result<(), TransmissionGateError> {
    if contract.is_transmission_authorized() {
        return Ok(());
    }

    if declassified_reason.is_some() {
        return Ok(());
    }

    Err(TransmissionGateError::NotAuthorized {
        contract_name: contract.name.clone(),
        label: contract.transmission.clone(),
    })
}

/// Audit record required when a contract's transmission label is weakened
/// (e.g., `local` -> `transmission` or `processing` -> `transmission`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LabelChangeRecord {
    pub label_changed_at: String,
    pub label_changed_by: String,
    pub label_change_reason: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LabelChangeAuditError {
    InvalidLabel(String),
    MissingAuditRecord { from: String, to: String },
    EmptyAuditField { field: &'static str },
}

fn label_rank(label: &str) -> Result<u8, LabelChangeAuditError> {
    match label {
        "local" => Ok(0),
        "processing" => Ok(1),
        "transmission" => Ok(2),
        other => Err(LabelChangeAuditError::InvalidLabel(other.to_string())),
    }
}

/// Enforce that any weakening of a transmission label (`from_label` -> `to_label`)
/// carries a complete `LabelChangeRecord`. Tightening or unchanged labels pass
/// without an audit record.
pub fn audit_label_change(
    from_label: &str,
    to_label: &str,
    record: Option<&LabelChangeRecord>,
) -> Result<(), LabelChangeAuditError> {
    let from_rank = label_rank(from_label)?;
    let to_rank = label_rank(to_label)?;
    if to_rank <= from_rank {
        return Ok(());
    }
    let rec = record.ok_or_else(|| LabelChangeAuditError::MissingAuditRecord {
        from: from_label.to_string(),
        to: to_label.to_string(),
    })?;
    if rec.label_changed_at.trim().is_empty() {
        return Err(LabelChangeAuditError::EmptyAuditField { field: "label_changed_at" });
    }
    if rec.label_changed_by.trim().is_empty() {
        return Err(LabelChangeAuditError::EmptyAuditField { field: "label_changed_by" });
    }
    if rec.label_change_reason.trim().is_empty() {
        return Err(LabelChangeAuditError::EmptyAuditField { field: "label_change_reason" });
    }
    Ok(())
}

fn signing_payload(contract_digest: &str, rendered_sha256: &str) -> Vec<u8> {
    format!("{}:{}", contract_digest, rendered_sha256).into_bytes()
}

/// Sign a rendered artifact and its source contract into an `AvReceipt`.
/// `declassified_reason` is `Some` when the contract did not carry a
/// `transmission` label and the operator authorized the crossing anyway.
pub fn sign_receipt(
    contract: &AvContract,
    rendered_bytes: &[u8],
    signing_key: &SigningKey,
    declassified_reason: Option<&str>,
) -> Result<AvReceipt, String> {
    let contract_bytes = serde_json::to_vec(contract)
        .map_err(|e| format!("Failed to serialize contract: {e}"))?;
    let contract_digest = format!("sha256:{}", sha256_hex(&contract_bytes));
    let rendered_sha256 = format!("sha256:{}", sha256_hex(rendered_bytes));

    let payload = signing_payload(&contract_digest, &rendered_sha256);
    let signature = signing_key.sign(&payload);

    let declassified = declassified_reason.is_some();
    let declassified_by = Some(hex::encode(signing_key.verifying_key().to_bytes()));

    Ok(AvReceipt {
        schema: "av/receipt/v1".to_string(),
        contract_name: contract.name.clone(),
        contract_digest,
        rendered_sha256,
        public_key_hex: hex::encode(signing_key.verifying_key().to_bytes()),
        signature_hex: hex::encode(signature.to_bytes()),
        timestamp_utc: Utc::now().to_rfc3339(),
        transmission_label: contract.transmission.clone(),
        declassified,
        declassified_reason: declassified_reason.map(|s| s.to_string()),
        declassified_by,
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
            transmission: "local".to_string(),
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
        let receipt = sign_receipt(&c, &rendered, &key, None).unwrap();
        verify_receipt(&rendered, &receipt).expect("valid receipt should verify");
    }

    #[test]
    fn test_tampered_rendered_bytes_rejected() {
        let c = sample_contract();
        let mut rendered = render_contract(&c).unwrap();
        let key = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &rendered, &key, None).unwrap();
        rendered[0] ^= 0xff;
        let err = verify_receipt(&rendered, &receipt).unwrap_err();
        assert!(err.contains("Rendered hash mismatch"));
    }

    #[test]
    fn test_tampered_signature_rejected() {
        let c = sample_contract();
        let rendered = render_contract(&c).unwrap();
        let key = SigningKey::generate(&mut OsRng);
        let mut receipt = sign_receipt(&c, &rendered, &key, None).unwrap();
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
        let receipt = sign_receipt(&c, &rendered, &key_a, None).unwrap();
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
        let receipt = sign_receipt(&c, &h1, &key, None).unwrap();
        verify_receipt_pinned(&h1, &receipt, &pinned).expect("web artifact receipt should verify");
    }

    #[test]
    fn test_second_contract_generalizes() {
        let raw = include_str!("../../../01_apps/.av/contracts/example-web-app.av");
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
        let receipt = sign_receipt(&c, &web, &key, None).unwrap();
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

    // S5.8 negative control: transmission label default and classification
    #[test]
    fn test_transmission_defaults_to_local() {
        let c = sample_contract();
        assert_eq!(c.transmission, "local");
        assert!(!c.is_transmission_authorized());
    }

    #[test]
    fn test_transmission_authorized_when_set() {
        let mut c = sample_contract();
        c.transmission = "transmission".to_string();
        assert!(c.is_transmission_authorized());
    }

    #[test]
    fn test_transmission_processing_not_authorized() {
        let mut c = sample_contract();
        c.transmission = "processing".to_string();
        assert_eq!(c.transmission, "processing");
        assert!(!c.is_transmission_authorized());
    }

    #[test]
    fn test_receipt_carries_transmission_label() {
        let mut c = sample_contract();
        c.transmission = "transmission".to_string();
        let rendered = render_web(&c);
        let key = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &rendered, &key, None).unwrap();
        assert_eq!(receipt.transmission_label, "transmission");
    }

    #[test]
    fn test_receipt_carries_processing_label_negative_control() {
        // Negative control: a processing-labeled contract's receipt must carry
        // "processing", not "transmission" — the gate's decision is visible.
        let mut c = sample_contract();
        c.transmission = "processing".to_string();
        let rendered = render_web(&c);
        let key = SigningKey::generate(&mut OsRng);
        let receipt = sign_receipt(&c, &rendered, &key, None).unwrap();
        assert_eq!(receipt.transmission_label, "processing");
        assert_ne!(receipt.transmission_label, "transmission");
    }

    #[test]
    fn test_receipt_carries_declassified_fields_when_declassified() {
        // A processing-labeled contract that is declassified must record
        // declassified=true, the reason, and the declassifier's public key.
        let mut c = sample_contract();
        c.transmission = "processing".to_string();
        let rendered = render_web(&c);
        let key = SigningKey::generate(&mut OsRng);
        let declassified_by = hex::encode(key.verifying_key().to_bytes());
        let receipt = sign_receipt(
            &c,
            &rendered,
            &key,
            Some("audit-approved-review"),
        )
        .unwrap();
        assert!(receipt.declassified);
        assert_eq!(
            receipt.declassified_reason.as_deref(),
            Some("audit-approved-review")
        );
        assert_eq!(receipt.declassified_by.as_deref(), Some(declassified_by.as_str()));
        assert_eq!(receipt.transmission_label, "processing");
    }

    #[test]
    fn test_receipt_not_declassified_when_transmission_label() {
        // A transmission-labeled contract signed without declassify must have
        // declassified=false and no reason. declassified_by records the signer
        // regardless of declassification — it's who signed, not who declassified.
        let mut c = sample_contract();
        c.transmission = "transmission".to_string();
        let rendered = render_web(&c);
        let key = SigningKey::generate(&mut OsRng);
        let declassified_by = hex::encode(key.verifying_key().to_bytes());
        let receipt = sign_receipt(&c, &rendered, &key, None).unwrap();
        assert!(!receipt.declassified);
        assert_eq!(receipt.declassified_reason, None);
        assert_eq!(receipt.declassified_by.as_deref(), Some(declassified_by.as_str()));
        assert_eq!(receipt.transmission_label, "transmission");
    }

    #[test]
    fn test_transmission_authorized_shared_function() {
        // The shared gate accepts transmission, rejects local/processing,
        // and accepts either when declassified.
        let mut c = sample_contract();

        c.transmission = "transmission".to_string();
        assert!(super::transmission_authorized(&c, None).is_ok());

        c.transmission = "local".to_string();
        assert!(super::transmission_authorized(&c, None).is_err());
        assert!(super::transmission_authorized(&c, Some("reason")).is_ok());

        c.transmission = "processing".to_string();
        assert!(super::transmission_authorized(&c, None).is_err());
        assert!(super::transmission_authorized(&c, Some("reason")).is_ok());

        let err = super::transmission_authorized(&c, None).unwrap_err();
        match err {
            super::TransmissionGateError::NotAuthorized { contract_name, label } => {
                assert_eq!(contract_name, c.name);
                assert_eq!(label, "processing");
            }
        }
    }

    #[test]
    fn test_declassified_invariant_reason_and_signer_always_set() {
        // declassified=true requires declassified_reason Some and declassified_by set;
        // declassified=false means no reason and no signer-credit-as-declassifier.
        let mut c = sample_contract();
        c.transmission = "processing".to_string();
        let rendered = render_web(&c);
        let key = SigningKey::generate(&mut OsRng);

        let by_declassified = sign_receipt(&c, &rendered, &key, Some("reason")).unwrap();
        assert!(by_declassified.declassified);
        assert_eq!(by_declassified.declassified_reason.as_deref(), Some("reason"));
        assert!(by_declassified.declassified_by.is_some());

        let not_decl = sign_receipt(&c, &rendered, &key, None).unwrap();
        assert!(!not_decl.declassified);
        assert_eq!(not_decl.declassified_reason, None);
        // declassified_by records the signer regardless; it is not None just because
        // declassified is false — but it is not declassification credit.
        assert!(not_decl.declassified_by.is_some());
    }

    #[test]
    fn test_label_weakening_requires_complete_audit_record() {
        let valid = super::LabelChangeRecord {
            label_changed_at: "2026-12-15T23:55:00Z".to_string(),
            label_changed_by: "ed25519:operator".to_string(),
            label_change_reason: "approved-release-export".to_string(),
        };

        // Weakening without record must fail closed.
        assert_eq!(
            super::audit_label_change("local", "transmission", None),
            Err(super::LabelChangeAuditError::MissingAuditRecord {
                from: "local".to_string(),
                to: "transmission".to_string(),
            })
        );
        assert_eq!(
            super::audit_label_change("processing", "transmission", None),
            Err(super::LabelChangeAuditError::MissingAuditRecord {
                from: "processing".to_string(),
                to: "transmission".to_string(),
            })
        );

        // Weakening with empty field must fail closed.
        let mut empty_reason = valid.clone();
        empty_reason.label_change_reason = "  ".to_string();
        assert_eq!(
            super::audit_label_change("local", "processing", Some(&empty_reason)),
            Err(super::LabelChangeAuditError::EmptyAuditField {
                field: "label_change_reason",
            })
        );

        // Weakening with complete record succeeds.
        assert!(super::audit_label_change("processing", "transmission", Some(&valid)).is_ok());

        // Tightening or unchanged succeeds without a record.
        assert!(super::audit_label_change("transmission", "processing", None).is_ok());
        assert!(super::audit_label_change("transmission", "local", None).is_ok());
        assert!(super::audit_label_change("processing", "processing", None).is_ok());
    }
}
