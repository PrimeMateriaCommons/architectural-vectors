//! Key-derived `.av` name construction.
//!
//! The `.av` name is self-certifying: the name *is* derived from the public key,
//! so the name authenticates the key — no CA, no registrar, no DNS root.
//!
//! Construction (parallel to Tor v3 onion addresses, with `.av` domain separation):
//!
//!     av_name = base32(PUBKEY | CHECKSUM | VERSION)
//!     CHECKSUM = SHA3_256("av checksum" | PUBKEY | VERSION)[:2]
//!
//! where:
//!   - PUBKEY   is the 32-byte Ed25519 master public key
//!   - VERSION  is one byte (0x01 for the `.av` v1 namespace)
//!   - CHECKSUM is the first 2 bytes of SHA3-256 over the domain-separated input

use base32::RFC4648;
use ed25519_dalek::{Signature as DalekSignature, Verifier, VerifyingKey};
use sha3::{Digest, Sha3_256};
use std::fmt;

/// Version byte for the `.av` v1 name namespace.
/// (0x01 — analogous to onion's 0x03.)
pub const AV_VERSION: u8 = 0x01;

/// Domain separator for the `.av` name checksum.
/// (Differs from onion's ".onion checksum" so `.av` and `.onion` addresses
/// are never confused even with identical keys.)
const AV_CHECKSUM_DOMAIN: &[u8] = b"av checksum";

/// Number of checksum bytes appended before the version byte.
const CHECKSUM_LEN: usize = 2;

/// Total name length: 32 (pubkey) + 2 (checksum) + 1 (version) = 35 bytes.
const NAME_BYTES_LEN: usize = 32 + CHECKSUM_LEN + 1;

/// A self-certifying `.av` name: `av1:<base32(pubkey | checksum | version)>`.
///
/// Constructed from an Ed25519 verifying key. The name authenticates the key —
/// whoever holds the private key controls the name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AvName([u8; NAME_BYTES_LEN]);

impl AvName {
    /// Derive an `AvName` from an Ed25519 verifying key.
    pub fn from_key(key: &VerifyingKey) -> Self {
        let pubkey = key.to_bytes();
        let checksum = compute_checksum(&pubkey);
        let mut bytes = [0u8; NAME_BYTES_LEN];
        bytes[..32].copy_from_slice(&pubkey);
        bytes[32..32 + CHECKSUM_LEN].copy_from_slice(&checksum);
        bytes[NAME_BYTES_LEN - 1] = AV_VERSION;
        AvName(bytes)
    }

    /// Parse an `AvName` from its base32-encoded string form.
    pub fn from_str(s: &str) -> Result<Self, AvNameError> {
        let stripped = s.strip_prefix("av1:").unwrap_or(s);
        let decoded = RFC4648.decode(stripped)
            .map_err(|_| AvNameError::InvalidBase32)?;
        if decoded.len() != NAME_BYTES_LEN {
            return Err(AvNameError::WrongLength {
                expected: NAME_BYTES_LEN,
                got: decoded.len(),
            });
        }
        let version = decoded[NAME_BYTES_LEN - 1];
        if version != AV_VERSION {
            return Err(AvNameError::WrongVersion { expected: AV_VERSION, got: version });
        }
        // Verify the checksum.
        let mut pk_array = [0u8; 32];
        pk_array.copy_from_slice(&decoded[..32]);
        let expected_checksum = compute_checksum(&pk_array);
        if decoded[32..32 + CHECKSUM_LEN] != expected_checksum[..] {
            return Err(AvNameError::ChecksumMismatch);
        }
        let mut bytes = [0u8; NAME_BYTES_LEN];
        bytes.copy_from_slice(&decoded);
        Ok(AvName(bytes))
    }

    /// Return the Ed25519 public key embedded in this name.
    pub fn public_key(&self) -> [u8; 32] {
        let mut pk = [0u8; 32];
        pk.copy_from_slice(&self.0[..32]);
        pk
    }

    /// Return the Ed25519 verifying key embedded in this name.
    pub fn verifying_key(&self) -> Result<VerifyingKey, signature::Error> {
        VerifyingKey::from_bytes(&self.public_key()).map_err(|_| signature::Error::new())
    }

    /// Return the full `.av` URI: `av1:<base32>`.
    pub fn uri(&self) -> String {
        format!("av1:{}", self.to_string())
    }

    /// Verify that an Ed25519 signature over `message` was made by the key
    /// embedded in this name.
    pub fn verify_signature(
        &self,
        message: &[u8],
        signature: &DalekSignature,
    ) -> Result<(), signature::Error> {
        let vk = self.verifying_key()?;
        vk.verify(message, signature).map_err(|_| signature::Error::new())
    }
}

impl fmt::Display for AvName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let encoded = RFC4648.encode(&self.0);
        write!(f, "{}", encoded)
    }
}

/// Compute the 2-byte checksum: `SHA3_256("av checksum" | PUBKEY | VERSION)[:2]`.
fn compute_checksum(pubkey: &[u8; 32]) -> [u8; CHECKSUM_LEN] {
    let mut hasher = Sha3_256::new();
    hasher.update(AV_CHECKSUM_DOMAIN);
    hasher.update(pubkey);
    hasher.update(&[AV_VERSION]);
    let result = hasher.finalize();
    let mut checksum = [0u8; CHECKSUM_LEN];
    checksum.copy_from_slice(&result[..CHECKSUM_LEN]);
    checksum
}

impl TryFrom<&VerifyingKey> for AvName {
    type Error = std::convert::Infallible;
    fn try_from(key: &VerifyingKey) -> Result<Self, Self::Error> {
        Ok(Self::from_key(key))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AvNameError {
    #[error("invalid base32 encoding")]
    InvalidBase32,
    #[error("wrong name length: expected {expected} bytes, got {got}")]
    WrongLength { expected: usize, got: usize },
    #[error("wrong version byte: expected {expected}, got {got}")]
    WrongVersion { expected: u8, got: u8 },
    #[error("checksum mismatch")]
    ChecksumMismatch,
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use signature::Signer as _Signer;

    #[test]
    fn derive_and_roundtrip() {
        let mut csprng = rand::rngs::OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let uri = name.uri();
        assert!(uri.starts_with("av1:"));
        let parsed = AvName::from_str(&uri).expect("should parse its own URI");
        assert_eq!(name, parsed);
    }

    #[test]
    fn checksum_protects() {
        let mut csprng = rand::rngs::OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let uri = name.uri();
        // Corrupt one character of the base32 → parse should fail.
        let mut bad = uri.chars().collect::<Vec<_>>();
        if let Some(c) = bad.iter_mut().find(|c| **c != '=' && **c != '1') {
            *c = if *c == 'A' { 'B' } else { 'A' };
        }
        let bad_str: String = bad.into_iter().collect();
        assert!(AvName::from_str(&bad_str).is_err());
    }

    #[test]
    fn version_rejection() {
        let mut csprng = rand::rngs::OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        // Tamper with the version byte.
        let mut bytes = name.0.clone();
        bytes[NAME_BYTES_LEN - 1] = 0x00;
        let tampered = AvName(bytes);
        let uri = format!("av1:{}", tampered);
        assert!(AvName::from_str(&uri).is_err());
    }

    #[test]
    fn name_authenticates_key() {
        let mut csprng = rand::rngs::OsRng;
        let k1 = SigningKey::generate(&mut csprng);
        let k2 = SigningKey::generate(&mut csprng);
        let n1 = AvName::from_key(&k1.verifying_key());
        let n2 = AvName::from_key(&k2.verifying_key());
        assert_ne!(n1, n2);
    }

    #[test]
    fn sign_and_verify() {
        let mut csprng = rand::rngs::OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let message = b"hello .av";
        let sig = signing_key.sign(message);
        assert!(name.verify_signature(message, &sig).is_ok());
        // Wrong message fails.
        assert!(name.verify_signature(b"tampered", &sig).is_err());
    }
}
