# PrismC: C Language Subsystem Integration Roadmap for the PrismEX Universe

> **Location:** `/home/citizen/Projects/PrismΛV/library/PrismC`  
> **Target Subsystem:** High-Performance C Native Runtime, ABI Bindings, and Formal Verification  
> **Compiler & Toolchain:** Clang/GCC/CompCert + PrismΞX (`rustc 1.101.0-dev`) + Lean 4 / TeX / Lean  
> **Governance:** Closed Error Model (R1–R10 compliant), OSCAL Attested, Strict Memory Safety  
> **Status:** Production Roadmap & Architecture Plan  

---

## 1. Executive Vision

**PrismC** establishes the foundational native C (C11/C23) integration stratum within the **PrismEX Universe**. While PrismEX and Lean 4 provide formal verification and higher-level invariant guarantees, native C remains the universal lingua franca for hardware acceleration, low-latency operating system primitives, POSIX integration, and legacy FFI interoperability.

PrismC integrates C into PrismEX not as an unchecked, unsafe bypass, but as a **formally attested, memory-bounded, and ABI-deterministic native tier**. All C source, headers, bindings, runtime shims, and verification suites reside strictly within [`/home/citizen/Projects/PrismΛV/library/PrismC`](file:///home/citizen/Projects/PrismΛV/library/PrismC).

```mermaid
flowchart TD
    subgraph PrismEX Formal Core
        Lean[Lean 4 / TeX / Lean Theorems]
        Governance[Governance Engine / Invariants]
        Rust[PrismΞX Toolchain / Rust Substrates]
    end

    subgraph PrismC Native Stratum
        Headers["include/prismc (C-ABI Headers & Types)"]
        Core["src/core (C Runtime & Memory Guard)"]
        FFI["src/ffi (Rust/Lean/WASM FFI Adapters)"]
        ProofBridge["proof/CInvariants.lean (Formal Models)"]
    end

    subgraph Verification & Safety Harness
        CBMC["Bounded Model Checking (CBMC / Frama-C)"]
        Sanitizers["ASan / UBSan / MSan Runtime Audits"]
        Kani["Kani Rust-C Boundary Prover"]
    end

    subgraph Artifact Deployment
        Artifacts["/home/citizen/Projects/ARTIFACTS/libprismc.a & .so"]
        Package["prismc-sdk-v0.1.0.tar.gz"]
    end

    Lean --> ProofBridge
    Rust --> FFI
    Governance --> ProofBridge
    ProofBridge --> Headers
    Headers --> Core
    Core --> FFI
    Core --> CBMC
    Core --> Sanitizers
    FFI --> Kani
    Core --> Artifacts --> Package
```

---

## 2. Core Architectural Pillars

### 2.1. Complete ABI Closure & Header Registry (`include/prismc/`)
* **Standard Compatibility:** C11 with optional C23 features (`-std=c11 -Wall -Wextra -Werror -pedantic`).
* **Deterministic Types:** Header-only primitives mirroring UOR κ-labels, 128/256-bit fixed-point arithmetic, and affine quantum-resource counters (`prismc_types.h`).
* **Zero-Copy FFI:** C-ABI exported functions compatible with Lean 4's `extern` convention and Rust's `extern "C"`.

### 2.2. Guarded Native Runtime (`src/core/`)
* **Bounded Allocation Arena:** Memory allocation enforced via bounded regions (`prismc_arena_t`) preventing fragmentation, heap exhaustion, and wild pointers.
* **Closed Error Propagation:** Integration with the PrismEX closed error model (R5). C functions return standardized `prismc_result_t` status codes with structured diagnostic payloads. No unhandled crashes or undefined behavior.

### 2.3. Formal Verification & Static Analysis Gate (`tests/verification/`)
* **CBMC / Frama-C Integration:** Mathematical verification of loop invariants, array bounds, pointer validity, and absence of null-pointer dereferences.
* **Lean 4 Proof Reflection:** Lean formalization of C execution semantics in [`proof/CInvariants.lean`](file:///home/citizen/Projects/PrismΛV/library/PrismC/proof/CInvariants.lean).
* **Sanitizer Pipeline:** Continuous automated testing under AddressSanitizer (ASan), UndefinedBehaviorSanitizer (UBSan), and MemorySanitizer (MSan).

---

## 3. Directory Layout Specification

In accordance with the PrismEX workspace standard, [`/home/citizen/Projects/PrismΛV/library/PrismC`](file:///home/citizen/Projects/PrismΛV/library/PrismC) is structured as follows:

```
/home/citizen/Projects/PrismΛV/library/PrismC/
├── README.md                      # This architecture & roadmap document
├── Makefile                       # Deterministic build harness (Clang/GCC)
├── CMakeLists.txt                 # Modern CMake build configuration
├── env.sh                         # Toolchain environment configuration
├── docs/
│   └── adr/
│       └── ADR-0001-C-Integration-Architecture.md # Formal architecture decision
├── include/
│   └── prismc/
│       ├── prismc.h               # Master umbrella header
│       ├── prismc_types.h         # Integral types, κ-labels, fixed-point math
│       ├── prismc_error.h         # Closed error model status codes
│       ├── prismc_arena.h         # Bounded memory arena allocator
│       └── prismc_ffi.h           # Lean 4 and Rust ABI export definitions
├── src/
│   ├── core/
│   │   ├── prismc_arena.c         # Arena allocation implementation
│   │   ├── prismc_error.c         # Diagnostic mapping & error registry
│   │   └── prismc_runtime.c       # Subsystem initialization & lifecycle
│   └── ffi/
│       ├── prismc_lean.c          # Lean 4 FFI bridge implementation
│       └── prismc_rust.c          # PrismΞX / Rust FFI shims
├── proof/
│   └── CInvariants.lean           # Lean 4 formal specification of C state invariants
├── tests/
│   ├── unit/                      # Criterion / Unity C unit tests
│   ├── verification/              # CBMC / Frama-C harnesses
│   └── ffi/                       # Roundtrip Rust <-> C and Lean <-> C test suites
└── scripts/
    ├── build_prismc.sh            # Local reproducible compile script
    └── package_artifacts.py       # Artifact packager into /home/citizen/Projects/ARTIFACTS
```

---

## 4. Phase-by-Phase Implementation Roadmap

| Phase | Milestone | Deliverables | Verification Oracle |
|---|---|---|---|
| **Phase 1** | **Scaffolding & Core Types** | Headers (`include/prismc`), directory tree, build harness (`Makefile`, `CMakeLists.txt`), toolchain `env.sh` | Clean build with `clang -Wall -Wextra -Werror` |
| **Phase 2** | **Guarded Memory & Closed Error Model** | Bounded Arena (`prismc_arena.c`), Error registry (`prismc_error.c`), standardized error handling | ASan + UBSan zero-leak, zero-UB pass |
| **Phase 3** | **Dual-Engine FFI Bridge** | Lean 4 extern bindings (`prismc_lean.c`), Rust FFI shims (`prismc_rust.c`), UOR-ADDR C-ABI integration | Bidirectional roundtrip test passing |
| **Phase 4** | **Formal Verification & Invariants** | `proof/CInvariants.lean`, CBMC bounded model checker harnesses | Lean theorem check + CBMC zero-unwind defect pass |
| **Phase 5** | **Universal Packaging & Orchestration** | `scripts/package_artifacts.py`, integration into `scripts/build_all_artifacts.py`, deployment to `ARTIFACTS/` | `libprismc.so`, `libprismc.a`, `prismc-sdk-v0.1.0.tar.gz` in `ARTIFACTS/` |

---

## 5. Security & Invariant Guarantees

1. **No Raw Unbounded Malloc:** Production code strictly uses the bounded arena (`prismc_arena_t`) with hard capacity boundaries.
2. **Fail-Closed Diagnostics:** Any boundary violation or internal assertion failure routes through `prismc_panic_handler()` logging an immutable audit record and gracefully unwinding without crashing host engines.
3. **Reproducibility (R10):** Builds are pinned to exact compiler flags (`-fPIC -fstack-protector-strong -D_FORTIFY_SOURCE=2 -O2`) ensuring byte-reproducible static and dynamic libraries.
