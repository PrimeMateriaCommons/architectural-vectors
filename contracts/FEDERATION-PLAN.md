<!-- s5-tensor: lambda=0.2273 irreducible=true transmission=transmission -->
# Federation Planning — Cross-Node Verification Protocol

## Scope
Design the cross-node verification protocol that consumes ML-DSA-87 signatures in place of HMAC-SHA256 for the federation residual.

## Prerequisites (now met)
- G1 governance owner established (local-operator, scope: apps/.av)
- S0–S1 drafted/templated; S2–S9 contracts drafted, execution not yet witnessed in `apps/.av`
- Residual register sealed (5 residuals, including federation-sig)
- ML-DSA-87 identified as target asymmetric algorithm (FIPS 204, Category 5)

## Federation Architecture (draft)

### Node Identity
- Each node generates an ML-DSA-87 keypair (seed form, 32 bytes).
- Public key distributed via X.509 (`id-ml-dsa-87`, OID `2.16.840.1.101.3.4.3.19`, NIST FIPS 204).
- Node identity = SHA-256 of public key, recorded in the local Merkle-DAG.

### Cross-Node Attestation
- Replace HMAC-SHA256 with ML-DSA-87 signatures on all attestations.
- Each signed attestation includes: subject digest, predicateType, node identity, timestamp.
- Recipients verify using the sender's public key (from X.509 cert or DAG lookup).

### Trust Model
- Local trust boundary: HMAC-SHA256 (symmetric, single-node).
- Federation trust boundary: ML-DSA-87 (asymmetric, cross-node, quantum-resistant).
- Transition: re-sign all existing attestations with ML-DSA-87 when federation activates.

### Residuals to Close
1. `federation-sig`: HMAC → ML-DSA-87 (this plan)
2. `prime-root-path`: PRIME_ROOT env var (already fixed via path config)
3. `lean4-instance`: Lean toolchain availability
4. `sqd-instance`: SQD crate builds/tests
5. `kuramoto-instance`: gate-decide crate builds/tests

## Next Steps
- Generate ML-DSA-87 keypair for local node
- Implement signing/verification with ML-DSA-87
- Design cross-node attestation exchange protocol
- Test against a second node (requires federation peer)
- Update residual register: mark federation-sig as `scheduled` with trigger "federation peer available"

## Verdict
NOT_EVALUATED — unchanged. Local federation prerequisites (key rotation, persisted bound attestation, two-key trust-store test, replay rejection) are complete, but G2 (witnessed) remains blocked on an external federation peer and G3 on a supplied Phase 7 package.
