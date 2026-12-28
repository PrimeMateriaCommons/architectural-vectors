# ADR-0269: DataFacts schema `schemas/agentfacts-av.schema.json`

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** ADR-0265 (AgentFacts schema), `PLAN_v1.0.md` (Phase 5)

## Context
DataFacts documents share the same envelope as AgentFacts — identified by `id`, attested via `x_av_attestation`, classified by `capabilities.modalities`.

## Decision
DataFacts reuse `agentfacts-av.schema.json` v1.0.0 with a `kind` discriminator (`agentfacts` | `datafacts`) distinguishing the two document classes. One schema, one schema constant (`archi-vectors/agentfacts/1`); the `kind` field makes the shared-ness explicit and prevents a dangling ADR-0269 reference. `capabilities.modalities` also carries `"data"` for DataFacts agents as a secondary classification.

## Consequences
- `test-agentfacts-schema.py` validates both AgentFacts and DataFacts instances.
- `emit_agentfacts.py` can emit either type by setting the appropriate modality.
