# ADR-0271: Least-disclosure public projection `NandaRegistry.public_projection`

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `scripts/nanda_registry.py`, `PLAN_v1.0.md` (Phase 5)

## Context
Public registry must not leak private agents or internal attestation details beyond what is needed.

## Decision
`public_projection(rec)` returns only:
- `id` (agent DID)
- `capabilities.modalities`
- `x_av_attestation` (revoked flag + signature_status)
- optional `certification`

Private agents (`private: true`) excluded from `get_index()` and fail with 403 on unauthorized `resolve()`.

## Consequences
- `test-least-disclosure.py` verifies private exclusion + authorized resolve.
- Least-disclosure is the default; full document requires authorization.
