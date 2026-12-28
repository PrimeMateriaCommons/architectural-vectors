# ADR-0266: NANDA Registry surface `scripts/nanda_registry.py`

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `scripts/conformance_nanda_e2e.py`, `PLAN_v1.0.md` (Phase 5)

## Context
NANDA attestation needs an in-memory registry over the `.av` store: agent registration/revocation, key rotation, tamper-evident delta chain, boundary gate (`transmission` only), capability query, A2A card export, `.well_known`.

## Decision
`NandaRegistry` class with:
- `register_agent` / `revoke_agent` / `rotate_key`
- `_append_delta` with HMAC-signed entries (`ml-dsa-87-sim:key_id:mac`)
- `verify_delta_chain` — monotonic seq, prev_entry_hash chain, signature re-derivation
- `transmission_authorized(label)` — only `"transmission"` crosses
- `register_tool` — fail-closed against `kappa/` `*.kappa` `claim_kappa`
- `public_projection` / `resolve` (authorized vs unauthorized) — least-disclosure
- `export_a2a_card` / `well_known`

## Consequences
- Delta chain is tamper-evident and monotonic (verified by test-delta-chain.py).
- Boundary gate blocks non-transmission labels (test-bridge-gate.py).
- Private agents excluded from public index (test-least-disclosure.py).
- Real-key provenance (`--private-key`) pending signer window — tracked in PLAN v1.0.16 follow-up.
