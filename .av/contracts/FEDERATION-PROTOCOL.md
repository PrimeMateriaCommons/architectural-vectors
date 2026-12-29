<!-- s5-tensor: lambda=0.1842 irreducible=true transmission=transmission -->
# Cross-Node Attestation Exchange Protocol

## Overview
Protocol for exchanging ML-DSA-87 signed attestations between federation nodes.

## Message Format
```json
{
  "protocol_version": "av/federation/v1",
  "node_id": "<sha256 of node public key>",
  "attestation": "<in-toto Statement v1>",
  "signature": "<ML-DSA-87 signature, base64>",
  "public_key": "<ML-DSA-87 public key, base64>",
  "timestamp": "<ISO-8601>"
}
```

## Exchange Flow
1. **Announce**: Node broadcasts its public key and node_id to peers.
2. **Request**: Peer requests attestation by subject digest.
3. **Respond**: Node sends signed attestation (ML-DSA-87 over Statement bytes).
4. **Verify**: Peer verifies signature using sender's public key.
5. **Acknowledge**: Peer sends signed acknowledgment (attestation digest + peer node_id).

## Trust Model
- No central authority. Trust is established by X.509 certificate exchange (SubjectPublicKeyInfo, `id-ml-dsa-87`, OID `2.16.840.1.101.3.4.3.19`, NIST FIPS 204).
- Each node maintains a local trust store of peer public keys.
- Revocation: node removes peer from trust store; no global revocation list in local-only mode.

## Failure Modes
- Signature mismatch → attestation rejected, peer flagged.
- Stale timestamp (>5min) → attestation rejected.
- Unknown peer → attestation queued pending trust establishment.

## Local-Only Testing
- Single node acts as both sender and receiver.
- Loopback exchange: sign with local private key, verify with local public key.
- No network required.
