# ADR-0272: Real-key provenance (`phase4-provenance.sh --private-key`)

- **Status:** Deferred
- **Date:** 2026-12-28
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `scripts/phase4-provenance.sh`, `PLAN_v1.0.md` (Phase 5)

## Context
Provenance currently runs DRY-RUN with ephemeral keypair. Real-key run needs a pinned builder key.

## Decision
Deferred pending signer window. `phase4-provenance.sh --private-key <path>` will:
1. Sign with real key
2. Validate `av.lock`
3. Emit attested manifest

## Consequences
- `chain_verdict: NOT_EVALUATED` preserved until real-key run completes.
- Dry-run evidence remains valid for code-path integrity; real-key signature untested.
