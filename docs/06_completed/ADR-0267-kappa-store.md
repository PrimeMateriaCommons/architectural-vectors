# ADR-0267: `.kappa` claim store under `kappa/`

- **Status:** Accepted
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `scripts/nanda_registry.py` (`register_tool`), `scripts/test-project-kappa.py`, `PLAN_v1.0.md` (Phase 5)

## Context
`NandaRegistry.register_tool` must verify that a `kappa_digest` resolves to a real `.kappa` file before accepting a tool — fail-closed.

## Decision
`kappa/` holds `.kappa` JSON files with:
- `kappa_version`, `claim_kappa` (sha256-prefixed self-digest excluding the `claim_kappa` field itself), `kappa_source`, `derived_from`
- Round-trip validation: recompute digest, compare to stored `claim_kappa`

## Consequences
- `test-project-kappa.py` creates and validates a `.kappa` file.
- `test-kappa-schema.py` validates all `kappa/*.kappa` files.
- `register_tool` globs `kappa/*.kappa` and matches `claim_kappa` exactly.
