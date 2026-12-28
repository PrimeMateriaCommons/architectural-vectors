# ADR-0265: AgentFacts / DataFacts schema `schemas/agentfacts-av.schema.json`

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `scripts/nanda_registry.py`, `scripts/conformance_nanda_e2e.py`, `PLAN_v1.0.md` (Phase 5)

## Context
Phase 5 NANDA attestation requires machine-verifiable AgentFacts/DataFacts documents. No schema existed — `.av` receipts were unstructured JSON.

## Decision
Add `schemas/agentfacts-av.schema.json` v1.0.0:
- Schema ID: `archi-vectors/agentfacts/1`
- Required fields: `id`, `agent_name`, `description`, `capabilities` (`modalities`), `metadata` (`x_av_attestation.signature_status` enum `active|revoked|pending`)
- Optional: `certification`, `skills` (name), `endpoints` (url URI)
- `additionalProperties: false`

## Consequences
- `test-agentfacts-schema.py` validates emission examples against the schema.
- `emit_agentfacts.py` writes `.av` documents into `kappa/` with `sha256:`-prefixed `agentfacts_hash`.
- Follows the Schema-Authoritative Model (emitters + validators conform strictly to JSON Schema).
