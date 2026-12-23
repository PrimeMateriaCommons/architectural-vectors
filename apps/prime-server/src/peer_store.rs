//! Peer store for signed `.av` resolver records.
//!
//! Prime-servers act as peers that hold signed resolver records for `.av` names.
//! A peer can publish its own record and query known peers for records by name.
//! This is the `.av`-native discovery layer — no HSDirs, no directory consensus,
//! just peer-to-peer lookup of signed records.
//!
//! Honest boundary: a single peer can lie or withhold. The caller must verify
//! the record's signature and expiry (via `av_record::verify_record`) before
//! trusting any content hash it returns.

use crate::av_name::AvName;
use crate::av_record::ResolverRecord;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// A peer in the `.av` discovery mesh: a reachable prime-server that may hold
/// signed resolver records.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Peer {
    /// The peer's `.av` name (key-derived).
    pub name: AvName,
    /// Reachable address(es) — host:port pairs the peer listens on.
    pub addresses: Vec<String>,
}

/// A signed resolver record stored in a peer's local store, with the time it
/// was last seen / refreshed.
#[derive(Clone, Debug)]
pub struct StoredRecord {
    pub record: ResolverRecord,
    pub received_at: u64,
}

/// In-memory peer store: maps `.av` names → signed resolver records, plus the
/// set of known peers.
#[derive(Clone, Debug, Default)]
pub struct PeerStore {
    records: Arc<RwLock<HashMap<String, StoredRecord>>>,
    peers: Arc<RwLock<Vec<Peer>>>,
}

impl PeerStore {
    /// Create an empty peer store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Store a signed resolver record, after verifying its signature and expiry.
    pub fn put(&self, record: ResolverRecord, now: u64) -> Result<(), StoreError> {
        // Verify before storing — never cache an unverified record.
        crate::av_record::verify_record(&record, now)?;

        let name_key = record.name.clone();
        let stored = StoredRecord {
            record,
            received_at: now,
        };

        self.records.write().unwrap().insert(name_key, stored);
        Ok(())
    }

    /// Look up a signed resolver record by `.av` name.
    pub fn get(&self, name: &AvName) -> Option<ResolverRecord> {
        self.records.read().unwrap().get(&name.uri()).map(|s| s.record.clone())
    }

    /// Look up a record by `.av` URI string.
    pub fn get_by_uri(&self, uri: &str) -> Option<ResolverRecord> {
        self.records.read().unwrap().get(uri).map(|s| s.record.clone())
    }

    /// List all stored record names.
    pub fn list_names(&self) -> Vec<String> {
        self.records.read().unwrap().keys().cloned().collect()
    }

    /// Add a known peer to the discovery mesh.
    pub fn add_peer(&self, peer: Peer) {
        let mut peers = self.peers.write().unwrap();
        if !peers.iter().any(|p| p.name == peer.name) {
            peers.push(peer);
        }
    }

    /// List all known peers.
    pub fn list_peers(&self) -> Vec<Peer> {
        self.peers.read().unwrap().clone()
    }

    /// Count stored records.
    pub fn record_count(&self) -> usize {
        self.records.read().unwrap().len()
    }

    /// Count known peers.
    pub fn peer_count(&self) -> usize {
        self.peers.read().unwrap().len()
    }

    /// Remove expired records (caller supplies current time).
    pub fn prune_expired(&self, now: u64) {
        let mut records = self.records.write().unwrap();
        records.retain(|_, stored| {
            let record = &stored.record;
            let expires_at = record.epoch.saturating_add(record.ttl);
            now <= expires_at
        });
    }
}

/// Errors from the peer store.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("record verification failed: {0}")]
    VerificationFailed(#[source] crate::av_record::RecordError),
}

impl From<crate::av_record::RecordError> for StoreError {
    fn from(err: crate::av_record::RecordError) -> Self {
        StoreError::VerificationFailed(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::av_name::AvName;
    use crate::av_record::build_record;
    use ed25519_dalek::SigningKey;
    use rand::rngs::OsRng;

    fn make_record(name: &AvName, signing_key: &SigningKey) -> ResolverRecord {
        build_record(
            name,
            signing_key,
            1,
            1_734_787_200,
            3600,
            &["relay1.av".to_string()],
            "sha256:abcdef",
        )
    }

    #[test]
    fn put_and_get() {
        let store = PeerStore::new();
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let record = make_record(&name, &signing_key);

        let now = 1_734_787_200 + 100;
        store.put(record.clone(), now).unwrap();
        let fetched = store.get(&name).expect("should find stored record");
        assert_eq!(fetched.name, record.name);
        assert_eq!(fetched.content_hash, "sha256:abcdef");
    }

    #[test]
    fn expired_record_rejected() {
        let store = PeerStore::new();
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let record = make_record(&name, &signing_key);

        // Record expires at epoch + ttl = 1734787200 + 3600.
        assert!(store.put(record, 1_734_787_200 + 3601).is_err());
    }

    #[test]
    fn add_and_list_peers() {
        let store = PeerStore::new();
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let peer = Peer {
            name,
            addresses: vec!["127.0.0.1:8443".to_string()],
        };
        store.add_peer(peer.clone());
        let peers = store.list_peers();
        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0].addresses, vec!["127.0.0.1:8443"]);
    }

    #[test]
    fn duplicate_peer_not_added() {
        let store = PeerStore::new();
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let peer = Peer {
            name,
            addresses: vec!["127.0.0.1:8443".to_string()],
        };
        store.add_peer(peer.clone());
        store.add_peer(peer);
        assert_eq!(store.peer_count(), 1);
    }

    #[test]
    fn prune_expired_removes() {
        let store = PeerStore::new();
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let record = make_record(&name, &signing_key);

        let now = 1_734_787_200 + 100;
        store.put(record.clone(), now).unwrap();
        assert_eq!(store.record_count(), 1);

        // Prune at a time past expiry.
        store.prune_expired(1_734_787_200 + 3601);
        assert_eq!(store.record_count(), 0);
    }

    #[test]
    fn record_name_key_matches() {
        let store = PeerStore::new();
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);
        let record = make_record(&name, &signing_key);

        store.put(record, 1_734_787_200 + 100).unwrap();
        let names = store.list_names();
        assert_eq!(names.len(), 1);
        assert!(names[0].starts_with("av1:"));
    }
}
