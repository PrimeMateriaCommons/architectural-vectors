# ADR-0273: Phase 5 closeout — NANDA attestation layer

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** PLAN_v1.0.md, ADR-0265 through ADR-0272, `scripts/nanda_registry.py`, `schemas/agentfacts-av.schema.json`

## Context
Phase 5 NANDA Attestation Layer needs a closeout record: schema, registry, kappa store, E2E conformance, namespace consolidation, least-disclosure, deferred real-key.

## Decision
Phase 5 closes with:
- `schemas/agentfacts-av.schema.json` v1.0.0 (AgentFacts + DataFacts)
- `scripts/nanda_registry.py` (registry surface)
- `kappa/` store (`*.kappa` claim files)
- `scripts/conformance_nanda_e2e.py` (9-script E2E suite, exit 0)
- `docs/06_completed/ADR-0265–0273` (namespace consolidation, schema, registry, kappa, E2E, least-disclosure, deferred real-key)
- `PLAN_v1.0.16` changelog entry

## Open items
- Real-key provenance (`phase4-provenance.sh --private-key`) pending signer window — ADR-0272.
- `chain_verdict: NOT_EVALUATED` preserved — no chain executed.
