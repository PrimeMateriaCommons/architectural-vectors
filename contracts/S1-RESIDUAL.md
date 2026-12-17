<!-- s5-tensor: lambda=0.1000 irreducible=true transmission=local -->
# S1 Residual Register (apps/.av)

- S1a contract format: established
- S1b typewriter: established (8/8 tests; B.6 partial)
- S1c render S0: established (13 jobs, deterministic, content-addressed)
- S1d generalization: established for 14 contract types (S0 + 5 supply-chain + 7 phase + attestation + typewriter-self); 11/11 fields covered by per-contract templates; renders verified
- S1e self-rendering: DECLARED — typewriter.av renders its declared contract outputs (render.py.tpl, templates, tests). Byte-identical rendering of render.py NOT achieved: template includes {{renderer_version}}/{{template_count}}/{{contract_count}} substitutions that the hand-written source does not contain. Difference declared: 1 byte (trailing newline from template). Closure path: strip template variables from render.py.tpl or add them to render.py source. Deferred.
- Template completeness: established for 14 contracts
- Determinism: established for S0 + 14 contract types
- Attestation completeness: partial — receipts unsigned (S2's work)

NOTE: 14 contracts exist as .av files. This is the contract inventory, not phase execution. S0 pipeline is built; S1 closing (S1e declared residual); S2-S9 specified but unexecuted.

Current-chain verdict: NOT_EVALUATED.

## HG-09 Misclassification Finding
- **Declared**: "environmental (not repo-editable)"
- **Actual**: `PRIME_ROOT` unset (path configuration)
- **Fix**: `PRIME_ROOT=/run/media/multiplic/AGI/prismagi/mount/PIRTM/prime-forge cargo xtask sync-apps`
- **Residual**: "environmental" label is a claim; this is the second time it was wrong (same as Blocker 3). Classification failure is itself a finding — the residual register's "environmental" label is a claim, and this is the second time it was wrong.
