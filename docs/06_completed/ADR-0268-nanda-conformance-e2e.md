# ADR-0268: NANDA E2E conformance `scripts/conformance_nanda_e2e.py`

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `scripts/nanda_registry.py`, `PLAN_v1.0.md` (Phase 5)

## Context
Phase 5 needed a single standalone conformance entry point that exercises registry, schema, emission, delta chain, least-disclosure, and boundary-gate behavior together — promoted from smoke check to standalone criterion.

## Decision
`conformance_nanda_e2e.py` runs 9 test scripts sequentially:
1. `test-project-kappa.py` — `.kappa` creation + digest round-trip
2. `test-kappa-schema.py` — validate all `kappa/*.kappa`
3. `test-agentfacts-schema.py` — AgentFacts schema validation (skip if jsonschema absent)
4. `emit_agentfacts.py` / `test-emit-agentfacts.py` — `.av` emission + hash correctness
5. `conformance_phase4.py` — Phase 4 determinism + provenance smoke
6. `test-delta-chain.py` — monotonic + tamper-evident delta chain
7. `test-least-disclosure.py` — private-agent exclusion + authorized resolve
8. `test-bridge-gate.py` — transmission-only boundary + fail-closed register_tool

Exit 0 = all pass. `chain_verdict: NOT_EVALUATED` preserved (no chain has executed; signal tracked deliberately).

## Consequences
- Phase 5 NANDA surface is executable and gated end-to-end.
- Real-key provenance run (`--private-key`) remains pending signer window.
