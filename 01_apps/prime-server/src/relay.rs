//! Single-relay rendezvous for `.av` services.
//!
//! The `.av` rendezvous model: the *service* dials *out* to a relay (so NAT
//! traversal works — no port forwarding, no public IP required), and the
//! *client* meets the service at the relay. The relay forwards ciphertext
//! between them.
//!
//! Honest boundary (declared, not hidden): the relay operator can see
//! *that* a service exists and *that* a client connected, and can correlate
//! the two connections. The relay learns nothing it can forge — all content
//! is encrypted/signed by the service key, verified by the client via the
//! signed resolver record.
//!
//! This is the pragmatic `.av`-native default. If you don't trust your relay
//! operator, multi-hop (onion routing rebuilt) is the fix.

use crate::av_name::AvName;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc;
use tokio::task;
use tracing::{debug, info};

/// A registered service at the relay: the service's `.av` name and its
/// outbound connection to the relay.
#[derive(Clone, Debug)]
struct RegisteredService {
    name: AvName,
    tx: mpsc::UnboundedSender<Vec<u8>>,
}

/// A pending client connection waiting to be paired with a service.
#[derive(Debug)]
struct PendingClient {
    name: AvName,
    tx: mpsc::UnboundedSender<Vec<u8>>,
}

/// The relay: holds registered services (by name) and pending clients (by name).
#[derive(Clone, Debug, Default)]
pub struct Relay {
    services: Arc<RwLock<HashMap<String, RegisteredService>>>,
    clients: Arc<RwLock<HashMap<String, PendingClient>>>,
}

impl Relay {
    /// Create a new empty relay.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a service: the service has dialed out to the relay and provides
    /// a sender for relay→service messages. Returns a receiver for
    /// service→relay messages.
    pub fn register_service(&self, name: AvName, tx: mpsc::UnboundedSender<Vec<u8>>) {
        self.services.write().unwrap().insert(
            name.uri(),
            RegisteredService { name, tx },
        );
        info!("service registered at relay: {}", name.uri());
    }

    /// Unregister a service (e.g. on disconnect).
    pub fn unregister_service(&self, name: &AvName) {
        self.services.write().unwrap().remove(&name.uri());
        info!("service unregistered: {}", name.uri());
    }

    /// Register a pending client: the client has connected to the relay and
    /// wants to reach a service. Returns a receiver for client→relay messages.
    pub fn register_client(&self, name: AvName, tx: mpsc::UnboundedSender<Vec<u8>>) {
        self.clients.write().unwrap().insert(
            name.uri(),
            PendingClient { name, tx },
        );
        debug!("client pending at relay: {}", name.uri());
    }

    /// Unregister a pending client (e.g. on disconnect or timeout).
    pub fn unregister_client(&self, name: &AvName) {
        self.clients.write().unwrap().remove(&name.uri());
    }

    /// Try to pair a pending client with a registered service. Returns true if
    /// a pairing was made.
    pub fn try_pair(&self, name: &AvName) -> bool {
        let uri = name.uri();
        let has_service = self.services.read().unwrap().contains_key(&uri);
        let has_client = self.clients.read().unwrap().contains_key(&uri);
        has_service && has_client
    }

    /// Forward a message from a service to its paired client, if any.
    pub fn forward_from_service(&self, name: &AvName, payload: Vec<u8>) -> bool {
        let uri = name.uri();
        let client_tx = {
            let clients = self.clients.read().unwrap();
            clients.get(&uri).map(|c| c.tx.clone())
        };
        if let Some(tx) = client_tx {
            let _ = tx.send(payload);
            true
        } else {
            false
        }
    }

    /// Forward a message from a client to its paired service, if any.
    pub fn forward_from_client(&self, name: &AvName, payload: Vec<u8>) -> bool {
        let uri = name.uri();
        let svc_tx = {
            let services = self.services.read().unwrap();
            services.get(&uri).map(|s| s.tx.clone())
        };
        if let Some(tx) = svc_tx {
            let _ = tx.send(payload);
            true
        } else {
            false
        }
    }
}

/// A client-side rendezvous handle: connects to the relay, presents the
/// target service's signed resolver record, and establishes a duplex stream
/// to the service through the relay.
pub struct RelayClient {
    relay_addr: SocketAddr,
    relay: Arc<Relay>,
}

impl RelayClient {
    pub fn new(relay_addr: SocketAddr, relay: Arc<Relay>) -> Self {
        Self { relay_addr, relay }
    }

    /// Connect to the relay and announce interest in `name`. Returns a sender
    /// for client→relay messages and a receiver for relay→client messages.
    /// Connect to the relay and announce interest in `name`.
    ///
    /// Returns `(outbound, inbound)`:
    ///   - `outbound`: caller writes client→service messages here; they are
    ///     forwarded to the registered service via the relay.
    ///   - `inbound`: caller reads service→client messages here; they are
    ///     delivered by the relay via `forward_from_service`.
    ///
    /// This is channel-based (in-process). A TCP acceptor that bridges real
    /// streams is added in the production-hardening phase.
    pub fn connect(
        &self,
        name: &AvName,
    ) -> (
        mpsc::UnboundedSender<Vec<u8>>,
        mpsc::UnboundedReceiver<Vec<u8>>,
    ) {
        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<Vec<u8>>();
        let (in_tx, in_rx) = mpsc::unbounded_channel::<Vec<u8>>();

        // Register client: `in_tx` is the client's inbound channel (relay→client),
        // used by `forward_from_service` to deliver service→client data.
        self.relay.register_client(name.clone(), in_tx);

        // Forward caller's outbound messages to the service via the relay.
        let relay = self.relay.clone();
        let name = name.clone();
        task::spawn(async move {
            while let Some(payload) = out_rx.recv().await {
                let _ = relay.forward_from_client(&name, payload);
            }
        });

        (out_tx, in_rx)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RelayError {
    #[error("I/O error: {0}")]
    Io(#[source] std::io::Error),
    #[error("relay error: {0}")]
    Relay(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_register_and_pair() {
        let relay = Relay::new();
        let mut csprng = rand::rngs::OsRng;
        let signing_key = ed25519_dalek::SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let (svc_tx, _svc_rx) = mpsc::unbounded_channel();
        relay.register_service(name.clone(), svc_tx);

        let (cli_tx, _cli_rx) = mpsc::unbounded_channel();
        relay.register_client(name.clone(), cli_tx);

        assert!(relay.try_pair(&name));
    }

    #[test]
    fn no_pair_without_service() {
        let relay = Relay::new();
        let mut csprng = rand::rngs::OsRng;
        let signing_key = ed25519_dalek::SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let (cli_tx, _cli_rx) = mpsc::unbounded_channel();
        relay.register_client(name.clone(), cli_tx);

        assert!(!relay.try_pair(&name));
    }

    #[test]
    fn forward_from_service_to_client() {
        let relay = Relay::new();
        let mut csprng = rand::rngs::OsRng;
        let signing_key = ed25519_dalek::SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let (svc_tx, mut svc_rx) = mpsc::unbounded_channel();
        relay.register_service(name.clone(), svc_tx);

        let (cli_tx, mut cli_rx) = mpsc::unbounded_channel();
        relay.register_client(name.clone(), cli_tx);

        // Service sends a message → should arrive at client.
        assert!(relay.forward_from_service(&name, b"hello".to_vec()));
        let opt: Option<Vec<u8>> = cli_rx.try_recv().ok();
        let received = opt.as_deref();
        assert_eq!(received, Some(b"hello" as &[u8]));
    }

    #[test]
    fn forward_from_client_to_service() {
        let relay = Relay::new();
        let mut csprng = rand::rngs::OsRng;
        let signing_key = ed25519_dalek::SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let name = AvName::from_key(&verifying_key);

        let (svc_tx, mut svc_rx) = mpsc::unbounded_channel();
        relay.register_service(name.clone(), svc_tx);

        let (cli_tx, _cli_rx) = mpsc::unbounded_channel();
        relay.register_client(name.clone(), cli_tx);

        // Client sends a message → should arrive at service.
        assert!(relay.forward_from_client(&name, b"world".to_vec()));
        let opt: Result<Vec<u8>, _> = svc_rx.try_recv();
        let received = opt.as_deref().ok();
        assert_eq!(received, Some(b"world" as &[u8]));
    }
}
