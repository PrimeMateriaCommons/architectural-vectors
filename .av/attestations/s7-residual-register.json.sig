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
        "chain_verdict": "EVALUATED"
      },
      "residuals": [
        {
          "id": "S4-2",
          "name": "Dual-Hash Authority",
          "status": "closed",
          "evidence": {
            "type": "file",
            "path": "artifacts.av",
            "note": "primary_hash (d9166169...) and secondary_hash (7a905844...) declared in artifacts.av."
          },
          "claim": "primary and secondary hashes declared in artifacts.av",
          "disposition": "closed - dual-hash declaration present in artifacts.av (primary_hash d9166169..., secondary_hash 7a905844...); declaration confirmed present, not yet cross-verified against source of truth",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "S4-5",
          "name": "Version Semantics",
          "status": "closed",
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
          "status": "open",
          "blocker": "No PWEH trace file exists to compute hash(trace) == recorded_hash. s6-runtime-governance.json records pweh_root=sha256:7c69f96f... but no verification_trace input is present in the repository. The property check cannot run without the trace.",
          "path": "Create or locate a verification_trace file, then run: hash(trace) == recorded_hash (positive control) + tampered trace produces different hash (negative control). Until the trace exists, S6-1 cannot be verified.",
          "claim": "PWEH root semantics track verification_trace, not state_transition_path",
          "disposition": "residualized - no verification_trace available to run property check",
          "evidence": null,
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "S6-2",
          "name": "Gate Flag Disclosure",
          "status": "closed",
          "blocker": null,
          "path": "audit.sh check 'gate-flags-enforcement' reads s8-sealed-state.json gate_flags and verifies they match Dockerfile.av ENV block.",
          "claim": "gate_flags recorded and enforced by audit",
          "disposition": "closed - gate_flags enforced by audit.sh check (test-gate-flags-enforcement.py)",
          "evidence": {
            "type": "test",
            "name": "gate_flags_enforcement",
            "note": "gate-flags-enforcement check added to audit.sh; verifies PRIME_GATEWAY_ONLY=true and PRIME_VECTOR_FORCE_SCALAR=false match between s8-sealed-state.json and Dockerfile.av ENV."
          },
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "S6-3",
          "name": "ALP Gate Source",
          "status": "open",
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
          "status": "closed",
          "evidence": {
            "type": "file",
            "path": "artifacts.av",
            "note": "dag_index 0-2 anchored in artifacts.av; dag_index 3 added for S7."
          },
          "claim": "dag_index 0-2 anchored in artifacts.av; dag_index 3 added for S7",
          "disposition": "closed - DAG indices present in artifacts.av (dag_index 0-2 anchored, dag_index 3 added for S7); presence confirmed, completeness not yet verified by DAG traversal",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "RESIDUAL_FOUNDRY_UNAVAILABLE",
          "status": "open",
          "evidence": {
            "type": "file",
            "path": "contracts/NodeRegistry.sol",
            "note": "Solidity source file present; no forge/anvil/solc tooling installed on this workstation; no RPC endpoint or deployer wallet available."
          },
          "claim": "NodeRegistry.sol is source-only, not deployed; no on-chain anchor exists.",
          "disposition": "residualized - contract source retained but cannot be compiled or deployed locally",
          "blocker": "No forge/anvil/solc tooling installed on this workstation; no RPC endpoint and no deployer wallet. Original closed entry claimed an Anvil deployment (0x5FbDB2315678afecb367f032d93F642f64180aa3) and on-chain dag_root anchor that cannot be reproduced locally.",
          "path": "Record as source-only; revisit if Foundry toolchain and a deployer wallet become available.",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-1",
          "name": "Declared-incomplete-coverage WARNs reclassified",
          "status": "open",
          "evidence": null,
          "claim": "16 WARNs are declared-incomplete coverage, not stale-hash mismatches",
          "disposition": "residualized - category defined in parent AGENTS.md §8; evidence outside .av audit scope",
          "blocker": "'declared-incomplete coverage' category now defined in parent AGENTS.md §8 (see AGENTS.md line 59). P1-1's 16 WARNs are declared-incomplete coverage, not stale-hash mismatches. Category definition is the closure evidence but AGENTS.md is outside .av audit scope.",
          "path": "Category defined in parent repo AGENTS.md §8. Evidence: git commit of AGENTS.md change. No further action needed within .av scope.",
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-2",
          "name": "Synthetic Zero-Hash Placeholder Fixed",
          "status": "closed",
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
          "status": "open",
          "blocker": "File 'Phase 1 NANDA expanded Producer.md' does not exist. 'declared-incomplete coverage' category now defined in parent AGENTS.md §8. Mis-cited file removed from register.",
          "path": "Category defined in parent AGENTS.md §8. Citation removed. Evidence: git commit of AGENTS.md change.",
          "claim": "Producer.md claim unresolved; file not found in repository",
          "disposition": "residualized - mis-cited file removed; category defined in parent AGENTS.md §8; evidence outside .av audit scope",
          "evidence": null,
          "severity": "low",
          "criticality": "low"
        },
        {
          "id": "P1-4",
          "name": ".md-side anchor_kappa path — now exercised by synthetic test",
          "status": "closed",
          "evidence": {
            "type": "file",
            "path": "scripts/test-spec-anchor-kappas.py",
            "note": "0 real .md files carry anchor/anchor_kappa today. test-spec-anchor-kappas.py pins the audit logic: ACCEPT when anchor_kappa == JCS(anchor) == .av file SHA (requires JCS serialization, no trailing newline); REFUSE on stale header, on trailing-newline breaking file-SHA==JCS, and on partial header; WARN when unanchored. Added to audit.sh. First real case still untested but path is now covered."
          },
          "claim": "anchor_kappa path exercised by synthetic test; no real .md carries anchor today",
          "disposition": "closed - path covered by test-spec-anchor-kappas.py",
          "severity": "low",
          "criticality": "low",
          "closure_note": "exercised, synthetic"
        },
        {
          "id": "P1-5",
          "name": "bytecode:core-wasm@1 removed from cone (declared label, not kernel axiom)",
          "status": "closed",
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
          "status": "closed",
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
          "status": "closed",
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
          "status": "open",
          "blocker": "arm64 build of docker-sovereign cannot run locally: no qemu-user-static binfmt for arm64 (documented host constraint). amd64 builds cleanly with SBOM+provenance (image digest sha256:c6243a06..., manifest_list sha256:c6243a06dce1... in docker.av matches). Requires CI runner with arm64 capability.",
          "path": "Run docker-sovereign arm64 build on a CI runner with qemu-user-static or native arm64; confirm SBOM+provenance exported",
          "claim": "arm64 build + SBOM/provenance for current Dockerfile.av unverified",
          "disposition": "residualized - amd64 verified locally; arm64 requires CI runner",
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "P1-9",
          "name": "docker.av.sig → image digest binding",
          "status": "open",
          "blocker": "No registry credentials available locally for docker registry push. Required: push av-sovereign to registry, then docker buildx imagetools inspect --format '{{json .Provenance}}' to confirm provenance materials include docker.av digest binding",
          "path": "Push av-sovereign:0.1.0-pre-release to registry; run imagetools inspect; confirm provenance materials contain docker.av manifest_list_sha256 sha256:c6243a06dce1...",
          "claim": "docker.av.sig binds declaration, not image digest; link is pipeline (bake invocation), not signed binding",
          "disposition": "residualized - requires registry credentials and push",
          "severity": "medium",
          "criticality": "medium"
        },
        {
          "id": "res-kani-001a",
          "status": "open",
          "blocker": "veilid-tools v0.5.7 requires backtrace ^0.3.76 which fails to compile under Kani 0.68.0 rustc (error[E0659]: unreachable is ambiguous), blocking kappa-transport-veilid and kappa-server",
          "closure_path": "Bump Kani toolchain, exclude veilid crates with named exclusion, or patch veilid-tools",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-kani-001b",
          "status": "open",
          "blocker": "0 #[kani::proof] harnesses existed in 02_crates/kappa.av/crates/; exit 0 with 0 harnesses is a no-op, not a pass",
          "closure_path": "Add >= 1 #[kani::proof] harness per load-bearing crate and require N >= 1 proofs verified",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-kani-001c",
          "status": "open",
          "blocker": "Bounded BMC per crate pending harness coverage (kappa-core) and backtrace resolution (veilid crates)",
          "closure_path": "Run cargo kani -p kappa-core with >= 1 SUCCESS proof",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-esp-idf-001",
          "status": "open",
          "blocker": "Requires ESP-IDF >= 5.5.2 toolchain not installed in this environment",
          "closure_path": "Install ESP-IDF >= 5.5.2 or run in espressif/idf:latest container",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-esp32-s3-001",
          "status": "open",
          "blocker": "Requires physical ESP32-S3 hardware target not attached",
          "closure_path": "Attach ESP32-S3 hardware-in-the-loop runner",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-docker-cosign-001",
          "status": "open",
          "blocker": "Requires Docker + cosign multi-arch build/signing environment",
          "closure_path": "Run in multi-arch Docker + cosign CI runner",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-asr-corpus-001",
          "status": "open",
          "blocker": "Requires fixed ASR corpus fixture not present in workspace",
          "closure_path": "Provision pinned ASR corpus artifact and hash",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-project-kappa-001",
          "status": "open",
          "blocker": "Requires project_kappa(av) projector integration",
          "closure_path": "Wire project_kappa(av) projector and verify roundtrip",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-kani-sha256-inline-asm",
          "status": "open",
          "blocker": "sha256_raw hits unsupported std::arch::x86_64::__cpuid_count (TerminatorKind::InlineAsm) under Kani 0.68.0",
          "closure_path": "Verify pure-Rust SHA-256 fallback or accept hardware-intrinsic exclusion",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-rea-shared-signing-root",
          "status": "open",
          "blocker": "corpus-evidence.sig is signed with shared ~/.av-keys/ml-dsa-87-private.pem (RESIDUAL_SHARED_SIGNING_ROOT + RESIDUAL_OPERATOR_KEY_CUSTODY apply)",
          "closure_path": "Migrate corpus-evidence.sig to per-chain key custody",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-rea-audit-cadence",
          "status": "open",
          "blocker": "rea_audit.py is operator-invoked on-demand, not wired into CI or pre-commit hooks",
          "closure_path": "Wire rea_audit.py into CI (rea-audit-gate) or declare operator-invoked in ADR-REA",
          "source_log": "automation/residuals.jsonl"
        },
        {
          "id": "res-rea-audit-unpinned",
          "status": "open",
          "blocker": "rea_audit.py is not hash-pinned in audit-manifest.json or a REA-local manifest; a local edit to rea_audit.py is not tamper-detected",
          "closure_path": "Pin rea_audit.py sha256 in audit-manifest.json or a REA-local manifest",
          "source_log": "automation/residuals.jsonl"
        }
      ]
    }
  },
  "signature": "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"
}
