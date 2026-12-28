# PrismMP: MicroPython Embedded & Edge Integration Blueprint

> **Location:** `/home/citizen/Projects/PrismΛV/library/PrismMP`  
> **Target Subsystem:** Resource-Constrained Embedded Runtime, Edge Proof Attestation, and MicroPython C-Module Integration  
> **Compiler & Toolchain:** PrismΞX (`rustc 1.101.0-dev`) + Clang/GCC + Lean 4 / TeX / Lean  
> **Governance:** Closed Error Model (Rules R1–R10), Bounded Memory Footprint (<64KB RAM), Zero-Panic  
> **Status:** Architecture Blueprint & Implementation Roadmap  

---

## 1. Executive Summary & Vision

**PrismMP** introduces a hardened, deterministic, resource-constrained **MicroPython (Python 3.4+) runtime integration** into the **PrismEX Universe**. 

While full-scale Python (`PrismPy`) and Rust (`PrismΞX`) power workstation, cloud, and cluster orchestration layers, edge devices, IoT sensors, bare-metal nodes, and real-time coprocessors operate under extreme memory and power constraints (often <128 KB SRAM and microsecond interrupt latency budgets).

PrismMP solves this challenge by embedding a customized, verifiable MicroPython core directly within the PrismEX ecosystem. All MicroPython native C modules (`modprismmp`), memory pool orchestrators, edge proof verifiers, and foreign function shims reside exclusively within [`/home/citizen/Projects/PrismΛV/library/PrismMP`](file:///home/citizen/Projects/PrismΛV/library/PrismMP).

```mermaid
flowchart TD
    subgraph PrismEX Formal Core
        Lean["Lean 4 Theorems (EdgeInvariants.lean)"]
        Governance["Governance Invariants & κ-Labels"]
        PrismC["PrismC (Bounded Arena Allocator)"]
    end

    subgraph PrismMP Embedded Runtime
        Core["MicroPython VM Core (Bytecode Execution)"]
        GC["Static Deterministic GC / Arena (<64KB Heap)"]
        ModPrism["modprismmp (Native C MicroPython Module)"]
        CarrierVerifier["Edge Carrier & Proof Attestor"]
    end

    subgraph Target Architectures
        UnixPort["POSIX / Linux Edge Daemon (ports/unix)"]
        MCU["Cortex-M / RISC-V Bare-Metal (ports/embedded)"]
        WASM["PrismWASM Sandboxed Edge Agent"]
    end

    subgraph Universal Packaging
        Artifacts["/home/citizen/Projects/ARTIFACTS/libprismmp.a & prismmp-sdk"]
    end

    Lean --> CarrierVerifier
    Governance --> ModPrism
    PrismC --> GC
    GC --> Core
    ModPrism --> Core
    CarrierVerifier --> ModPrism
    Core --> UnixPort
    Core --> MCU
    Core --> WASM
    Core --> Artifacts
```

---

## 2. Architectural Pillars

### 2.1. Hardened MicroPython VM Core (`src/core/`)
- **Deterministic GC:** The garbage collector operates within a statically bound heap (configurable between 16 KB and 256 KB) without operating system page allocations (`sbrk`/`mmap`).
- **Emergency Exception Buffer:** Pre-allocated exception memory ensures that MemoryError and system diagnostics never trigger out-of-memory cascades.
- **Fail-Closed Execution:** Any unhandled VM exception or heap exhaustion translates directly to a `PRISMMP_ERR_VM_HALT` diagnostic, halting execution predictably rather than corrupting host memory.

### 2.2. Native Invariant Module (`modprismmp`) (`src/mod/`)
Exposes Python-level APIs under the `import prismmp` namespace:
- `prismmp.verify_carrier(kappa_bytes, payload_bytes) -> bool`: Validates UOR κ-carrier integrity using the underlying C/Rust engine.
- `prismmp.hash(data) -> bytes`: Cryptographic 256-bit carrier hash computation.
- `prismmp.fixed_mul(a, b) -> int`: 64.64 deterministic fixed-point scalar arithmetic.
- `prismmp.mem_stats() -> dict`: Real-time audit of allocated bytes, free pool, and high watermark.

### 2.3. Dual FFI and Rust/Lean Verification Bridge (`src/ffi/` & `proof/`)
- **PrismC Interoperability:** MicroPython strings, bytearrays, and custom user objects map directly to `prismc_bytes_t` and `prismc_carrier_t` structures.
- **Formal Invariant Specification:** [`proof/EdgeInvariants.lean`](file:///home/citizen/Projects/PrismΛV/library/PrismMP/proof/EdgeInvariants.lean) specifies formal constraints on heap boundedness, garbage collection cycles, and carrier proof verification.

---

## 3. Directory Layout Specification

The [`/home/citizen/Projects/PrismΛV/library/PrismMP`](file:///home/citizen/Projects/PrismΛV/library/PrismMP) directory follows the standard PrismEX layout:

```
/home/citizen/Projects/PrismΛV/library/PrismMP/
├── README.md                          # Subsystem blueprint and architecture roadmap
├── Makefile                           # Production build harness (Clang/GCC/MicroPython)
├── env.sh                             # Toolchain and path environment setup
├── docs/
│   └── adr/
│       └── ADR-0001-MicroPython-Integration.md # Formal architecture decision record
├── include/
│   └── prismmp/
│       ├── prismmp.h                  # Umbrella public header
│       ├── prismmp_types.h            # MicroPython object mappings & error codes
│       ├── prismmp_vm.h               # VM initialization, heap and lifecycle
│       └── modprismmp.h               # MicroPython C-extension module definitions
├── src/
│   ├── core/
│   │   ├── prismmp_vm.c               # VM instance management and execution loop
│   │   └── prismmp_gc.c               # Static heap and allocator constraints
│   ├── mod/
│   │   └── modprismmp.c               # Python-callable 'prismmp' built-in module
│   └── ffi/
│       └── prismmp_bridge.c           # Bridge to PrismC and PrismΞX substrates
├── proof/
│   └── EdgeInvariants.lean            # Lean 4 formal proofs of heap and VM invariance
├── ports/
│   ├── unix/
│   │   └── main.c                     # Standalone CLI / POSIX embedding runner
│   └── embedded/
│       └── hal.c                      # Hardware abstraction stubs for MCU/edge
├── tests/
│   ├── unit/                          # C-level unit test harness
│   └── python/                        # MicroPython script regression test suite
└── scripts/
    ├── build_prismmp.sh               # Standalone compilation automation
    └── package_artifacts.py           # Release deployment to ARTIFACTS/
```

---

## 4. Phase-by-Phase Implementation Roadmap

| Phase | Milestone | Key Deliverables | Verification Oracle |
|---|---|---|---|
| **Phase 1** | **Scaffolding & Architecture Blueprint** | Directory tree, umbrella headers (`include/prismmp/`), `README.md`, `ADR-0001`, build harness (`Makefile`, `env.sh`) | Clean header lint with Clang/GCC |
| **Phase 2** | **Deterministic VM Core & Static Allocator** | `src/core/prismmp_vm.c`, bounded heap manager `prismmp_gc.c`, closed error codes | Static heap zero-leak audit under ASan/UBSan |
| **Phase 3** | **MicroPython Native Module (`modprismmp`)** | Python module `prismmp` exposing `verify_carrier`, `hash`, `mem_stats` | MicroPython script test pass (`tests/python/test_carrier.py`) |
| **Phase 4** | **Lean 4 Formal Invariants** | `proof/EdgeInvariants.lean` proving memory upper bound and carrier evaluation safety | `lean proof/EdgeInvariants.lean` theorem pass |
| **Phase 5** | **Packaging & Universal Orchestrator Integration** | `scripts/package_artifacts.py`, packaging into `ARTIFACTS/`, inclusion in `scripts/build_all_artifacts.py` | `libprismmp.a`, `prismmp-sdk-v0.1.0.tar.gz` in `ARTIFACTS/` |

---

## 5. Security, Memory & Operational Invariants

1. **Static Memory Ceiling:** Total heap consumption is hard-capped (default: 64 KB). Any attempt to exceed the boundary raises a trapped `MemoryError` without crashing host processes.
2. **Deterministic Execution:** Eliminates non-deterministic dictionary hashing and arbitrary thread preemption, ensuring edge code executes with repeatable timing characteristics.
3. **Fail-Closed Carrier Admission:** Workloads running on MicroPython nodes must supply valid cryptographic carrier tokens; unverified scripts are rejected prior to execution.
