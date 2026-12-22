//! Signed `.av` resolver record (`av/resolver-record/v1`).
//!
//! The resolver record is the signed descriptor that binds a key-derived
//! `.av` name to a content hash and a list of relays. It is the `.av`
//! analogue of the Tor onion service descriptor — signed by the service
//! key, with epoch, TTL, relay endpoints, and content hash.
//!
//! The signature on this record is the only trust root: whoever holds the
//! private key can publish a new record; anyone can verify it.
//!
//! Layout (canonical JSON):
//! {
//!   "av": "av/resolver-record/v1",
//!   "name": "av1:<base32...>",          // key-derived .av name
//!   "generation": 1,                    // monotonically increasing
//!   "epoch": 1734787200,                // Unix seconds of record issuance
//!   "ttl": 3600,                        // seconds until record expires
//!   "relays": ["relay1.av", "relay2.av"], // peer/DHT endpoints for rendezvous
//!   "content_hash": "sha256:...",       // κ label of the served content
//!   "sig": {                            // Ed25519 signature over the canonical record
//!     "alg": "ed25519",
//!     "key": "av1:<base32...>",
//!     "value": "<base64>"
//! }
//! }

use crate::av_name::AvName;
use base64::{engine::general_purpose, Engine as _};
use ed25519_dalek::{Signature as DalekSignature, Signer, SigningKey, Verifier};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha3::{Digest, Sha3_256};

/// Canonical record format identifier.
pub const RECORD_FORMAT: &str = "av/resolver-record/v1";

/// A signed resolver record.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolverRecord {
    pub av: String,
    pub name: String,
    pub generation: u64,
    pub epoch: u64,
    pub ttl: u64,
    pub relays: Vec<String>,
    pub content_hash: String,
    pub sig: SignatureInfo,
}

/// Signature information on the record.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignatureInfo {
    pub alg: String,
    pub key: String,
    pub value: String, // base64-encoded Ed25519 signature
}

/// Canonical byte encoding for signing: all fields except `sig`,
/// serialized as deterministic JSON with sorted keys.
fn canonical_bytes(record: &ResolverRecord) -> Vec<u8> {
    let mut m = Map::new();
    m.insert("av".to_string(), Value::String(record.av.clone()));
    m.insert("name".to_string(), Value::String(record.name.clone()));
    m.insert("generation".to_string(), Value::Number(record.generation.into()));
    m.insert("epoch".to_string(), Value::Number(record.epoch.into()));
    m.insert("ttl".to_string(), Value::Number(record.ttl.into()));
    m.insert(
        "relays".to_string(),
        Value::Array(record.relays.iter().map(|r| Value::String(r.clone())).collect()),
    );
    m.insert(
        "content_hash".to_string(),
        Value::String(record.content_hash.clone()),
    );

    let mut sorted: Map<String, Value> = Map::new();
    let mut keys: Vec<String> = m.keys().cloned().collect();
    keys.sort();
    for k in &keys {
        sorted.insert(k.clone(), m.remove(k).unwrap());
    }

    serde_json::to_vec(&Value::Object(sorted)).expect("canonical JSON serialization")
}

/// Build a signed resolver record.
pub fn build_record(
    name: &AvName,
    signing_key: &SigningKey,
    generation: u64,
    epoch: u64,
    ttl: u64,
    relays: &[String],
    content_hash: &str,
) -> ResolverRecord {
    let name_str = name.uri();

    let record = ResolverRecord {
        av: RECORD_FORMAT.to_string(),
        name: name_str.clone(),
        generation,
        epoch,
        ttl,
        relays: relays.to_vec(),
        content_hash: content_hash.to_string(),
        sig: SignatureInfo {
            alg: "ed25519".to_string(),
            key: name_str.clone(),
            value: String::new(),
        },
    };

    // Compute canonical bytes (sig empty), sign, then fill in.
    let canon = canonical_bytes(&record);
    let sig = signing_key.sign(&canon);
    let sig_bytes = sig.to_bytes();
    let sig_b64 = general_purpose::STANDARD.encode(&sig_bytes);

    ResolverRecord {
        sig: SignatureInfo {
            alg: "ed25519".to_string(),
            key: name_str,
            value: sig_b64,
        },
        ..record
    }
}

/// Verify a resolver record's signature and validity.
pub fn verify_record(record: &ResolverRecord, now: u64) -> Result<(), RecordError> {
    // Check format.
    if record.av != RECORD_FORMAT {
        return Err(RecordError::WrongFormat {
            expected: RECORD_FORMAT.to_string(),
            got: record.av.clone(),
        });
    }

    // Check expiry.
    let expires_at = record.epoch.saturating_add(record.ttl);
    if now > expires_at {
        return Err(RecordError::Expired { expires_at, now });
    }

    // Reconstruct canonical bytes with sig blanked, then verify.
    let name = AvName::from_str(&record.name).map_err(RecordError::InvalidName)?;
    let vk = name
        .verifying_key()
        .map_err(|_| RecordError::InvalidKey)?;

    let record_for_signing = ResolverRecord {
        sig: SignatureInfo {
            alg: "ed25519".to_string(),
            key: record.name.clone(),
            value: String::new(),
        },
        ..record.clone()
    };

    let canon = canonical_bytes(&record_for_signing);
    let sig_bytes = general_purpose::STANDARD.decode(&record.sig.value).map_err(|_| RecordError::BadSignature)?;
    let sig = DalekSignature::from_slice(&sig_bytes).map_err(|_| RecordError::BadSignature)?;

    vk.verify(&canon, &sig).map_err(|_| RecordError::BadSignature)?;

    Ok(())
}

/// Compute the content hash (κ label) of arbitrary bytes.
pub fn content_hash(data: &[u8]) -> String {
    let mut hasher = Sha3_256::new();
    hasher.update(data);
    let result = hasher.finalize();
    format!("sha256:{}", hex::encode(result))
}

#[derive(Debug, thiserror::Error)]
pub enum RecordError {
    #[error("wrong record format: expected {expected}, got {got}")]
    WrongFormat { expected: String, got: String },
    #[error("record expired: expires_at={expires_at}, now={now}")]
    Expired { expires_at: u64, now: u64 },
    #[error("invalid name: {0}")]
    InvalidName(#[source] crate::av_name::AvNameError),
    #[error("invalid key embedded in name")]
    InvalidKey,
    #[error("bad signature")]
    BadSignature,
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use rand::rngs::OsRng;

    #[test]
    fn build_and_verify() {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let record = build_record(
            &name,
            &signing_key,
            1,
            1_734_787_200,
            3600,
            &["relay1.av".to_string()],
            "sha256:abcdef",
        );

        assert_eq!(record.av, RECORD_FORMAT);
        assert_eq!(record.name, name.uri());
        assert_eq!(record.sig.alg, "ed25519");

        // Verify at a time within TTL.
        assert!(verify_record(&record, 1_734_787_200 + 100).is_ok());
        // Verify after expiry fails.
        assert!(verify_record(&record, 1_734_787_200 + 3601).is_err());
    }

    #[test]
    fn tampered_record_fails() {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let mut record = build_record(
            &name,
            &signing_key,
            1,
            1_734_787_200,
            3600,
            &["relay1.av".to_string()],
            "sha256:abcdef",
        );
        // Tamper with content hash.
        record.content_hash = "sha256:tampered".to_string();
        assert!(verify_record(&record, 1_734_787_200 + 100).is_err());
    }

    #[test]
    fn wrong_key_fails() {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let record = build_record(
            &name,
            &signing_key,
            1,
            1_734_787_200,
            3600,
            &["relay1.av".to_string()],
            "sha256:abcdef",
        );

        // Verify with a different key.
        let wrong_key = SigningKey::generate(&mut csprng);
        let wrong_vk = wrong_key.verifying_key();
        let wrong_name = AvName::from_key(&wrong_vk);
        let mut wrong_record = record.clone();
        wrong_record.name = wrong_name.uri();
        assert!(verify_record(&wrong_record, 1_734_787_200 + 100).is_err());
    }

    #[test]
    fn content_hash_deterministic() {
        let h1 = content_hash(b"hello");
        let h2 = content_hash(b"hello");
        assert_eq!(h1, h2);
        assert!(h1.starts_with("sha256:"));
        let h3 = content_hash(b"world");
        assert_ne!(h1, h3);
    }

    #[test]
    fn emits_cross_arch_determinism_manifest() {
        // A fixed test-only key keeps the signature stable across runners.
        let signing_key = SigningKey::from_bytes(&[7; 32]);
        let name = AvName::from_key(&signing_key.verifying_key());
        let record = build_record(
            &name,
            &signing_key,
            1,
            1_734_787_200,
            3600,
            &["relay1.av".to_string(), "relay2.av".to_string()],
            &content_hash(b"architectural-vectors-determinism-v1"),
        );
        assert!(verify_record(&record, 1_734_787_200 + 1).is_ok());

        let manifest = serde_json::json!({
            "schema": "prime-server-determinism/v1",
            "vectors": {
                "content_hash_hello": content_hash(b"hello"),
                "resolver_record": {
                    "canonical": String::from_utf8(canonical_bytes(&record)).unwrap(),
                    "content_hash": record.content_hash,
                    "name": record.name,
                    "signature": record.sig.value,
                }
            }
        });
        println!(
            "AV_DETERMINISM_MANIFEST={}",
            serde_json::to_string(&manifest).unwrap()
        );
    }
}
