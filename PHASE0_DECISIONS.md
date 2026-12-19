# Phase 0 Decision Record — tex.av Architecture Alignment

Repository: `/run/media/multiplic/AGI/archi-vectors/01_apps` (canonical archi-vectors tree)
Status: locked / signed off
Decision date: 2026-12-19

These 12 decisions resolve every open architectural fork in the implementation
plan. They are the single source for the tex.av schema, adapter, validator, and
cut scope. No ambiguous enum values or path references remain.

## 1. Bonding Rule (schema/adapter fork 1 of 5)

A **strong bond** pairs a `.tex` source with a `.lean` contract artifact that is
kernel-checked by Lean 4.37.0 via `lake build` (exit 0). A **weak bond** is a
prose-only `.tex` source with no Lean contract (kernel-checked refutations out
of scope). Bonding is determined by extension: `.lex.tex` modules and `.tex +
.lean` pairs are strong; prose-only `.tex` is weak.

## 2. signature_status enum (schema/adapter fork 2 of 5)

4-value set: `["pending-release", "unsigned", "signed", "invalid"]`, matching the
canonical `document.av` / `verdict.av` convention. Propagated to `document.av`,
`verdict.av`, and `tex.av`. Conditional invariant:
`signature_status ∈ {signed, invalid}` requires non-null `signature`;
`signature_status ∈ {pending-release, unsigned}` requires null `signature`.

## 3. transmission enum (schema/adapter fork 3 of 5)

Required 3-value set: `["local", "processing", "transmission"]`. Propagated
consistently to `document.av`, `verdict.av`, and `tex.av`.

## 4. Canonical docs_dir (schema/adapter fork 4 of 5)

`docs/tex/` (project-relative). Replaces `crates/prime-kernel/crates/prismpm/docs/`.

## 5. check_id source (schema/adapter fork 5 of 5)

`check_id` is derived from the `lake build` manifest hash
(`lake-manifest.json` SHA-256 digest). Falls back to the stdout/trace digest only
when no manifest is emitted. Strong-bond `cone_state: closed` requires a
non-null `check_id`.

## 6. closed_negation reachability (cut decision 1 of 7)

`cone_state: closed` is closed-only: it is derived strictly from `lake build`
exit 0 plus a checked-module count. Lean-checked refutations are out of scope;
no refutation path is admitted. Non-zero lake exit aborts generation (no `.av`
emitted).

## 7. Target tree (cut decision 2 of 7)

`crates/prime-kuramoto/src/Kuramoto/` is the canonical target tree for the
hand-written Lean 4.37.0 Kuramoto proofs. `prime-forge/...` is not the target.

## 8. Delete vs. park — vendor/lexlean/ (cut decision 3 of 7)

`vendor/lexlean/` (broken symlink) is **deleted**, not parked in `legacy/`. The
lexlean layer is falsified and must not remain in active build/audit paths.

## 9. Delete vs. park — .lex.tex modules (cut decision 4 of 7)

`.lex.tex` modules (including
`archi-vectors/crates/prime-kuramoto/src/Kuramoto/DeterministicCore.lex.tex` and
siblings) are **deleted**, not parked.

## 10. Delete vs. park — vendor/lexlean ADRs ADR-0002–0006 (cut decision 5 of 7)

The vendor/lexlean ADRs ADR-0002 through ADR-0006 are **deleted**, not parked.

## 11. s5-markdown-hook.py location (cut decision 6 of 7)

Canonical location: `apps/.av/scripts/s5-markdown-hook.py`. Relocated there if
present elsewhere.

## 12. bot_budget: 0 semantics (cut decision 7 of 7)

`bot_budget: 0` means **declared-not-executable**: the channel may not execute
agent/bot code at runtime. The Lean/lake check step is the `host_runtime`, but
with budget 0 no execution is permitted; the `.av` record is a static attestation
only.

## Completion criteria (Phase 0)

[x] All 12 decisions documented and signed off (5 schema/adapter forks + 7 cut
    decisions).
[x] No ambiguous enum values or path references remain: signature_status is the
    4-value set (matching canonical document.av), transmission is required
    3-value, docs_dir is docs/tex/, check_id is the lake build manifest hash,
    closed_negation is closed-only.
