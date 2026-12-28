# ADR-0270: ADR namespace consolidation (`docs/adr/` vs `docs/06_completed/`)

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `docs/adr/ADR-0011-lean-av-emit-adapter.md`, `docs/06_completed/`

## Context
ADRs were scattered: `docs/adr/` for proposed/draft ADRs, Phase 5 completed ADRs had no home. PLAN v1.0.12 noted the need to document `docs/adr/` vs `docs/06_completed/` namespaces.

## Decision
- `docs/adr/` — proposed / draft / in-progress ADRs (e.g., ADR-0011 lean.av emit-only adapter).
- `docs/06_completed/` — accepted + closed ADRs (ADR-0265 through ADR-0273, Phase 5 NANDA surface).

## Consequences
- Clear namespace split: `06_completed/` = closed, `adr/` = open.
- ADR-0265–0273 live in `docs/06_completed/`; ADR-0011 remains in `docs/adr/` (proposed).
