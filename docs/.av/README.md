# docs/.av — ADR documentation chain

This is the **doc-layer** chain for the six ADRs (ADR-001…ADR-006), layered on top of the library chain at `.av/`.

## Chain completeness decision — subset

The docs chain is a **subset** of the library's S2–S9 stack, not a full duplicate chain:

- **S1 (fields)**: present — every ADR `.av` contract carries `anchor_kappa`, `cone`, `scope`, `verdict`, `source_path`, `source_hash`.
- **S4 (catalog)**: present — `artifacts.av` + `manifest.json` catalog the 6 contracts, each with `verdict: NOT_EVALUATED`.
- **S8 (predecessor)**: present — `artifacts.av.layered_predecessor` links to the `.av/` chain DAG root.
- **Verdict**: `NOT_EVALUATED`, scoped `adr-docs`.

The remaining library layers are **N/A for the doc layer** and are stated here rather than re-implemented:

- **S2 (build provenance)** — reframed as typewriter provenance (renderer version and source); there is no build to attest.
- **S3 (reproducible builds)** — reframed as typewriter render determinism (same `.md` bytes → same `.av` bytes).
- **S5 (cone check)** — run by `scripts/s5-markdown-hook.py`; emits `attestations/s5-cone-check.json`.
- **S6 (runtime governance)** — N/A (static document, no runtime).
- **S7 (residual register)** — the four layer-boundary residuals below are the docs register; preserved as `NOT_EVALUATED`.
- **S8 (seal)** — predecessor link only; no separate sealed state for the docs chain.
- **S9 (governance)** — no separate docs governance doc; governed by the library's S9.

## Predecessor link decision — pinned at authoring time

`artifacts.av.layered_predecessor.dag_root` = `sha256:f416cf166ca42e94fa69aa0d793a05572a19381277e4223e42a635ff864d6c83`

This is **pinned at authoring time**: it records the `.av/` DAG root these ADRs were written against. It is **not auto-updated** when `.av/` changes. When `.av/` changes, the docs chain maintainer must intentionally re-point and re-sign this link. This is correct because the ADRs describe a snapshot of the library state they were authored against.

## Audit decision — separate audit

The docs chain has its own audit run via `audit.sh --target docs/.av/` (or an equivalent `docs/.av/scripts/audit.sh`), independent of the library audit at `.av/scripts/audit.sh`. Two chains, two exit codes. The library audit's exit code says nothing about the docs chain.

## Documentation-steward key location

The steward's private key is held **outside the repository** (OS keychain / TPM / password-encrypted at rest at a path separate from the library key). Only the public key (`keys/ml-dsa-87-public.pem`) lives in this repo. `artifacts.av` and each contract are signed with the steward key; `.sig` files live alongside their attestations and are verified offline before the chain is considered sealed.
