
## ADR Namespacing Convention (Option B)

- **Unprefixed `ADR-*`:** `apps/.av/contracts/` (canonical series: `ADR-0001`–`ADR-0003`, plus `ADR-0174` deliberately assigned out-of-sequence; `0004–0173` unused).
- **`PF-ADR-*`:** `contracts/` (meta-layer series: `PF-ADR-001`–`PF-ADR-006`).
- **`PK-ADR-*`:** `crates/prime-kernel/crates/prismpm/docs/` (e.g., `PK-ADR-0002-ml-dsa-87-holo-and-av-signing.{md,av}`).

## .tex edit lifecycle (tex.av / spec prism/av-tex/1)

1. **Edit** the `.tex` source document under the canonical `docs/tex/` directory.
2. **Recompute** `source_hash` (`sha256:`) over the edited `.tex` bytes.
3. **Review** the record fields: `source_path`, `source_hash`, `claim_level`, `claim`,
   `cone_state`, `cone`, `method`, `chain_verdict`, `signature`, `signature_status`,
   `transmission`, and (strong bond) `contract_path`, `contract_kappa`, `kernel_version`,
   `check_id`.
4. **Run** `python3 apps/.av/scripts/test-tex-schema.py` to validate the record
   (fail-closed; any invariant violation raises `ValueError`).

## Bonding rules (tex.av)

| Bond   | Source form                          | Contract fields (`contract_path`, `contract_kappa`, `kernel_version`, `check_id`) |
|--------|--------------------------------------|-------------------------------------------------------------------------------------|
| weak   | prose-only `.tex`, no Lean contract  | all `null`                                                                          |
| strong | `.tex` + `.lean` kernel-checked by `lake build` (exit 0), Lean 4.37.0 | all non-null; `kernel_version == lean 4.37.0` |

## Conditional invariants (tex.av)

- `signature_status ∈ {signed, invalid}` ⇒ `signature` is non-null.
- `signature_status ∈ {pending-release, unsigned}` ⇒ `signature` is null.
- `cone_state == closed` ⇒ `check_id` non-null and `lake build` exits 0; `kernel_version == lean 4.37.0`.
- `transmission ∈ {local, processing, transmission}` (required).

## Document Lifecycle & Sync Procedure

- **Sync on `.md` edits:** When editing a governance `.md` that has a companion `.av` anchor, recompute `source_hash` (`sha256sum`) in the `.av`, manually review the fields for semantic alignment, and run `python3 apps/.av/scripts/test-document-schema.py` (or `apps/.av/scripts/audit.sh`).
- **Self-description vs. attestation:** `cone_state: closed` in a governance `.av` is the document's own claim about its subject matter — not an attested verdict. Attestation (signed kappa bundle + chain anchor) applies only to `kappa-*.json.sig`; governance `.av` documents are not anchored and carry `signature_status: "pending-release"` / `signature: null` until release signing.

- **Scope & affirmative rule:** Applies to all `document.av`-validated governance `.av`s (`AV-`, `PF-`, and `PK-` series) and `tex.av`-validated `.tex` records. **Only** `kappa-*.json.sig` bundles are attested verdicts and anchored; governance `.av`s are structurally validated, content-bound via `source_hash`, and not anchored.
- **Enforcement split:** `audit.sh` (`set -euo pipefail`) gates on `test-verdict-schema.py`, `test-document-schema.py`, `test-tex-schema.py` (enforcing `source_hash` and strong-bond contract rules), and `test-mcp-parity.py`. The field semantic review is documentation-only (convention, no hook/CI check); `verify-engine-hash.mjs` (signing preflight), `s5-markdown-hook.py` (S5 hook), and `run_tests.py` (full suite) are outside `audit.sh`.

## tex.av catalog entries

- `contracts/tex.av` — schema contract (spec `prism/av-tex/1`, contract_id `tex-schema`)
- `library/tex.av` — ExecuteChannel adapter component (`bot_budget: 0`, declared-not-executable)
- `library/manifest.json` — `tex` added as component 20 (was 19)

