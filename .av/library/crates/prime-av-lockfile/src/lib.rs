//! `prime-av-lockfile` — pins `.av` inputs (`av.toml`) to immutable cryptographic digests.
//!
//! Distinct from `manifest.json` (which pins toolchain/env/artifacts for the Copy Machine).
//! Per ADR-0005 §4.1: `av.lock` and `manifest.json` are distinct artifacts; one does not
//! substitute for the other.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A single lockfile entry: an `.av` input path bound to its immutable digest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LockEntry {
    /// Relative path to the `.av` input file.
    pub path: PathBuf,
    /// `sha256:<64hex>` digest of the file's canonical bytes.
    pub digest: String,
}

/// The `av.lock` file: ordered map of `.av` input path → digest.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct LockFile {
    pub entries: BTreeMap<String, LockEntry>,
}

/// Compute `sha256:<hex>` digest of a file's bytes.
pub fn file_digest(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("failed to read {path:?}: {e}"))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

/// Create a new empty lockfile.
pub fn new_lockfile() -> LockFile {
    LockFile::default()
}

/// Pin an `.av` input file: compute its digest and add it to the lockfile.
/// Returns the updated lockfile.
pub fn pin_av_input(lockfile: &mut LockFile, rel_path: &str, path: &Path) -> Result<(), String> {
    let digest = file_digest(path)?;
    let entry = LockEntry {
        path: PathBuf::from(rel_path),
        digest,
    };
    lockfile.entries.insert(rel_path.to_string(), entry);
    Ok(())
}

/// Verify that all pinned `.av` inputs still match their recorded digests.
/// Returns `Ok(())` if all match; `Err(String)` listing any mismatches.
pub fn verify_lock(lockfile: &LockFile, base_dir: &Path) -> Result<(), String> {
    let mut failures = Vec::new();
    for (rel_path, entry) in &lockfile.entries {
        let full = base_dir.join(rel_path);
        let actual = match file_digest(&full) {
            Ok(d) => d,
            Err(e) => {
                failures.push(format!("{rel_path}: unreadable ({e})"));
                continue;
            }
        };
        if actual != entry.digest {
            failures.push(format!(
                "{rel_path}: locked digest={} != actual digest={}",
                entry.digest, actual
            ));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "av.lock verification failed:\n{}",
            failures.join("\n")
        ))
    }
}

/// Serialize lockfile to JSON bytes (deterministic, sorted keys).
pub fn serialize_lockfile(lockfile: &LockFile) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(lockfile).map_err(|e| format!("failed to serialize av.lock: {e}"))
}

/// Deserialize lockfile from JSON bytes.
pub fn deserialize_lockfile(bytes: &[u8]) -> Result<LockFile, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("failed to parse av.lock: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_digest_is_deterministic() {
        let tmp = std::env::temp_dir().join("av_lockfile_test_digest.txt");
        std::fs::write(&tmp, b"hello world").unwrap();
        let d1 = file_digest(&tmp).unwrap();
        let d2 = file_digest(&tmp).unwrap();
        assert_eq!(d1, d2);
        assert!(d1.starts_with("sha256:"));
        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn pin_and_verify_roundtrip() {
        let mut lf = new_lockfile();
        let tmp = std::env::temp_dir().join("av_lockfile_test_pin.txt");
        std::fs::write(&tmp, b"pin me").unwrap();
        pin_av_input(&mut lf, "av_lockfile_test_pin.txt", &tmp).unwrap();
        assert!(verify_lock(&lf, &std::env::temp_dir()).is_ok());
        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn verify_detects_tampering() {
        let mut lf = new_lockfile();
        let tmp = std::env::temp_dir().join("av_lockfile_test_tamper.txt");
        std::fs::write(&tmp, b"original").unwrap();
        pin_av_input(&mut lf, "av_lockfile_test_tamper.txt", &tmp).unwrap();
        // Change the file after pinning.
        std::fs::write(&tmp, b"tampered").unwrap();
        let base = std::env::temp_dir();
        assert!(verify_lock(&lf, &base).is_err());
        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn lockfile_serializes_and_deserializes() {
        let mut lf = new_lockfile();
        let tmp = std::env::temp_dir().join("av_lockfile_test_ser.txt");
        std::fs::write(&tmp, b"serde").unwrap();
        pin_av_input(&mut lf, "av_lockfile_test_ser.txt", &tmp).unwrap();
        let bytes = serialize_lockfile(&lf).unwrap();
        let lf2 = deserialize_lockfile(&bytes).unwrap();
        assert_eq!(lf, lf2);
        std::fs::remove_file(&tmp).ok();
    }
}
