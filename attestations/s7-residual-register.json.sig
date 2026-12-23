{
  "bundle": {
    "_type": "https://in-toto.io/Statement/v1",
    "subject": [
      {
        "name": "av-cli",
        "digest": {
          "sha256": "d9166169f7e5e3113601c97c1bc726f35f3041a5c3745e3cecea76c2a9838ea6"
        }
      }
    ],
    "predicateType": "https://av/residual-register/v1",
    "predicate": {
      "ci_state": {
        "fast_gate": "18/18 PASS",
        "layer_c_host": "PASS (7a905844...)",
        "layer_b_nix": "PASS (nix 2.36.0, kappa-registry flake evaluable)",
        "layer_a_docker": "PASS (d9166169...)",
        "chain_verdict": "NOT_EVALUATED"
      },
      "residuals": [
        {
          "id": "S4-2",
          "name": "Dual-Hash Authority",
          "status": "CLOSED",
          "evidence": {
            "type": "file",
            "path": "artifacts.av",
            "note": "primary_hash (d9166169...) and secondary_hash (7a905844...) declared in artifacts.av."
          },
          "claim": "primary and secondary hashes declared in artifacts.av",
          "disposition": "closed - dual-hash declaration verified",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "S4-5",
          "name": "Version Semantics",
          "status": "CLOSED",
          "evidence": {
            "type": "file",
            "path": "artifacts.av",
            "note": "release: pre-release declared in artifacts.av."
          },
          "claim": "release declared as pre-release in artifacts.av",
          "disposition": "closed - pre-release status documented",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "S6-1",
          "name": "PWEH Root Semantics",
          "status": "RESIDUALIZED",
          "blocker": "PWEH hash tracks verification_trace, not state_transition_path; 'state walks accepted as S6 semantics' was a definition change, not a property verification. No check confirms hash(trace) == recorded_hash.",
          "path": "Run a check: compute PWEH hash over the trace, assert hash(trace) == recorded_hash (positive case), and assert a tampered trace produces a different hash (negative case). Until that check exists and passes, the property is unverified.",
          "claim": "PWEH root semantics track verification_trace, not state_transition_path",
          "disposition": "residualized - PWEH verification_trace semantics accepted by definition, not verified by property check",
          "evidence": null,
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "S6-2",
          "name": "Gate Flag Disclosure",
          "status": "RESIDUALIZED",
          "blocker": "gate_flags recorded in s8-sealed-state.json predicate but audit.sh does not read or verify them. Recording is not enforcement.",
          "path": "Add an audit.sh check that reads s8-sealed-state.json gate_flags and confirms they match the image's actual env (PRIME_GATEWAY_ONLY, PRIME_VECTOR_FORCE_SCALAR).",
          "claim": "gate_flags not yet verified against image env",
          "disposition": "residualized - gate_flags recorded in S8 sealed state but not enforced by audit",
          "evidence": null,
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "S6-3",
          "name": "ALP Gate Source",
          "status": "RESIDUALIZED",
          "blocker": "ALP gate evaluated mock_manifest, not live_qpu.",
          "path": "Requires physical QPU integration (future hardware milestone).",
          "claim": "ALP gate evaluated mock_manifest, not live_qpu",
          "disposition": "residualized - requires physical QPU integration",
          "severity": "low",
          "criticality": "medium"
        },
        {
          "id": "S6-4",
          "name": "DAG Completeness",
          "status": "CLOSED",
          "evidence": {
            "type": "file",
            "path": "artifacts.av",
            "note": "dag_index 0-2 anchored in artifacts.av; dag_index 3 added for S7."
          },
          "claim": "dag_index 0-2 anchored in artifacts.av; dag_index 3 added for S7",
          "disposition": "closed - DAG completeness verified",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "RESIDUAL_FOUNDRY_UNAVAILABLE",
          "status": "CLOSED",
          "evidence": {
            "type": "file",
            "path": "artifacts.av",
            "note": "Foundry v1.10.1 installed; NodeRegistry deployed to Anvil at 0x5FbDB2315678afecb367f032d93F642f64180aa3; dag_root 52b40648... anchored on-chain."
          },
          "claim": "Foundry v1.10.1 installed; NodeRegistry deployed to Anvil; dag_root anchored on-chain",
          "disposition": "closed - foundry deployed and on-chain",
          "severity": "none",
          "criticality": "none"
        },
        {
          "id": "P1-1",
          "name": "Declared-incomplete-coverage WARNs reclassified",
          "status": "RESIDUALIZED",
          "evidence": null,
          "claim": "16 WARNs are declared-incomplete coverage, not stale-hash mismatches",
          "disposition": "residualized - 'declared-incomplete' not a defined category in AGENTS.md §8; same failure as P1-3",
          "blocker": "'declared-incomplete coverage (AGENTS.md §8)' is not a defined category in AGENTS.md §8 (grep returned no matches). The closure was a label change, not a resolution. Same failure as P1-3.",
          "path": "Either define the 'declared-incomplete' category in AGENTS.md §8 with explicit rules (owner-supplies-later, no-reopen), or mark the 16 binding warnings as mis-cited and remove the citation. Do not reclassify into an undefined category.",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-2",
          "name": "Synthetic Zero-Hash Placeholder Fixed",
          "status": "CLOSED",
          "evidence": {
            "type": "grep-absent",
            "pattern": "blake3:000",
            "paths": [
              "01_apps/.av/bytecode",
              "01_apps/.av/contracts",
              "01_apps/.av/01_apps",
              "01_apps/.av/dotnet",
              "01_apps/.av/scripts"
            ],
            "note": "core-wasm-declared.av compiler_semantics_kappa zero hash replaced with null; bytecode.av schema allows null; cone dependency on compiler:blake3 removed."
          },
          "claim": "blake3:000 zero hash removed from core-wasm-declared.av compiler_semantics_kappa",
          "disposition": "closed - grep-absent verified on 01_apps/.av",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-3",
          "name": "Producer.md claim unresolved",
          "status": "RESIDUALIZED",
          "blocker": "File 'Phase 1 NANDA expanded Producer.md' does not exist in the repository. 'declared-incomplete coverage' is not a defined category in AGENTS.md §8. The closure was a label change, not a resolution.",
          "path": "Either locate the mis-cited file and record its path, or remove the citation from the register entirely. Do not reclassify with an undefined category.",
          "claim": "Producer.md claim unresolved; file not found in repository",
          "disposition": "residualized - mis-cited artifact; no such file exists; 'declared-incomplete' is not a defined category in AGENTS.md §8",
          "evidence": null,
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-4",
          "name": ".md-side anchor_kappa path — now exercised by synthetic test",
          "status": "CLOSED (exercised, synthetic)",
          "evidence": {
            "type": "file",
            "path": "scripts/test-spec-anchor-kappas.py",
            "note": "0 real .md files carry anchor/anchor_kappa today. test-spec-anchor-kappas.py pins the audit logic: ACCEPT when anchor_kappa == JCS(anchor) == .av file SHA (requires JCS serialization, no trailing newline); REFUSE on stale header, on trailing-newline breaking file-SHA==JCS, and on partial header; WARN when unanchored. Added to audit.sh. First real case still untested but path is now covered."
          },
          "claim": "anchor_kappa path exercised by synthetic test; no real .md carries anchor today",
          "disposition": "closed - path covered by test-spec-anchor-kappas.py",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-5",
          "name": "bytecode:core-wasm@1 removed from cone (declared label, not kernel axiom)",
          "status": "CLOSED",
          "evidence": {
            "type": "grep-absent",
            "pattern": "bytecode:core-wasm@1",
            "paths": [
              "02_crates",
              "01_apps/.av"
            ],
            "note": "zero Lean sources declare bytecode:core-wasm@1; declared label removed from core-wasm-declared.av cone per rule 10 (non-closed states -> cone absent). Same fabrication class as compiler:blake3 zero hash."
          },
          "claim": "bytecode:core-wasm@1 declared label removed from core-wasm-declared.av cone",
          "disposition": "closed - grep-absent verified on 02_crates and 01_apps/.av",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-6",
          "name": "compiler_semantics_kappa: null consumer policy",
          "status": "CLOSED",
          "blocker": null,
          "path": "Documented: null means 'no compiler semantics claim'; emitters fail-closed on null (emit_png_anchors.py:115 _SEM_KAPPA_RE); downstream readers must state accept/refuse policy.",
          "claim": "compiler_semantics_kappa null consumer policy documented",
          "disposition": "closed - consumer policy documented in contracts/ADR-0004-kappa-producer.av",
          "evidence": {
            "type": "file",
            "path": "contracts/ADR-0004-kappa-producer.av",
            "note": "compiler_semantics_kappa null consumer policy: null = 'no compiler semantics claim'. Emitters fail-closed on null. Downstream readers must declare accept/refuse policy. bytecode.av schema allows null per rule 10."
          },
          "severity": "none",
          "criticality": "none"
        },
        {
          "id": "P1-7",
          "name": "prismpm-1.2.av retired (decision: retire with prismpm, do not recompute)",
          "status": "CLOSED",
          "evidence": {
            "type": "file",
            "path": "scripts/project_kappa.py",
            "note": "prismpm-1.2.av source_hash is blake3:; kappa.av enforces sha256:. Retired per ADR-0177 deprecation — do not recompute; the .av is not a live claim. The projector refuses it (BAD_HASH_FORMAT); that refusal is a named negative test candidate. Recorded as closed retirement, not a live anchor."
          },
          "claim": "prismpm-1.2.av retired per ADR-0177; not recomputed",
          "disposition": "closed - BAD_HASH_FORMAT refusal; recorded as retirement",
          "severity": "none",
          "criticality": "none"
        },
        {
          "id": "P1-8",
          "name": "Arm64 + SBOM/provenance closure for current Dockerfile.av",
          "status": "RESIDUALIZED",
          "blocker": "CI run 50897819072 predates commits 91bcd45 and 634a589; provenance was against the old Dockerfile, not current HEAD's Dockerfile.av.",
          "path": "One fresh CI run against HEAD closes both: arm64 build of docker-sovereign + SBOM/provenance export for the current Dockerfile.av.",
          "claim": "arm64 build + SBOM/provenance for current Dockerfile.av unverified",
          "disposition": "residualized - requires fresh CI run against HEAD (run 50897819072 predates Dockerfile changes)",
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "P1-9",
          "name": "docker.av.sig → image digest binding",
          "status": "RESIDUALIZED",
          "blocker": "Provenance materials not verified against docker.av digest; cannot run imagetools inspect locally without registry push.",
          "path": "Push image to registry; run docker buildx imagetools inspect <image> --format '{{json .Provenance}}' | jq '.materials'; if docker.av appears in materials, chain closes; otherwise binding is pipeline-only (standard SLSA).",
          "claim": "docker.av.sig binds declaration, not image digest; link is pipeline (bake invocation), not signed binding",
          "disposition": "residualized - requires registry push + imagetools inspect to verify provenance materials include docker.av digest",
          "severity": "medium",
          "criticality": "medium"
        }
      ]
    }
  },
  "signature": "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"
}
