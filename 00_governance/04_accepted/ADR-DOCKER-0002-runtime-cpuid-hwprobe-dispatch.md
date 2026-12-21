# ADR-DOCKER-0002: Runtime CPUID / hwprobe Dispatch & Cross-ISA Fallbacks

- **Status:** Accepted
- **Series:** DOCKER-0002 (Phase 2 — Runtime Dispatch & Cross-ISA Fallbacks)
- **Source:** [Architectural Vectors and Docker.txt](file:///run/media/multiplic/AGI/archi-vectors/00_governance/02_proposals/Architectural%20Vectors%20and%20Docker.txt)
- **Chain verdict:** NOT_EVALUATED (preserved)

## Decision

All performance-critical vector kernels must resolve capabilities at container startup via `CPUID` (x86 Leaf `0x7:0` / AVX10 versioned leaf), `getauxval(AT_HWCAP)` (ARM SVE/SVE2), or `riscv_hwprobe` (RISC-V RVV 1.0), with `SIMDe` / `sse2neon` for legacy intrinsic portability.

## Completion Criteria

- Startup capability probe logs selected ISA tier without crashing on hybrid P/E-core topologies.
- Differential tests against the scalar reference satisfy `max|y − y_ref| < 1e-9` across scalar, AVX2, and SVE/NEON paths (or defer to the owning crate's ADR if no vector kernel resides in the service).
- **Rollback:** Disable vector dispatch via env flag to fall back to scalar reference.

## Phase 2 Closure

CI workflow: `.github/workflows/phase2-closure.yml` (per-arch matrix: amd64 ubuntu-24.04, arm64 ubuntu-24.04-arm).

|Check|Gate|Status|
|---|---|---|
|Startup capability probe logs ISA tier|`PRIME_GATEWAY_ONLY=1 ./target/release/prime-server`, health `/health` returns `OK`|[x]|
|ISA tier detection (CPUID / getauxval) without crash on hybrid P/E-core|`ISA tier: detected=<tier> active=<tier>` logged at startup|[x]|
|Scalar rollback via env flag|`PRIME_VECTOR_FORCE_SCALAR=1` forces `active=scalar`|[x]|
|Differential parity (vector vs scalar, `max|y − y_ref| < 1e-9`)|Deferred to uor-matmul-kernels owning crate ADR (its parity.rs covers CB-01 .. CB-07)|deferred|

CI run URL: https://github.com/PrimeMateriaCommons/architectural-vectors/actions/runs/50913485532 (green: amd64 + arm64)

**Note:** prime-server itself is an HTTP/gRPC gateway with no vector math kernel of its own; per ADR-DOCKER-0002 §Completion Criteria, vector-kernel correctness defers to the owning crate's ADR (uor-matmul-kernels). Prime-server's Phase 2 contribution is the startup CPUID/hwprobe probe + scalar rollback flag, both implemented and verified above.
