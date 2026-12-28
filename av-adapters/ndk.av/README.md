# PrismNDK: Android Native Development Kit & JNI Formal Invariant Subsystem

> **Location:** `/home/citizen/Projects/PrismΛV/library/PrismNDK`  
> **Target Subsystem:** Android Native Development Kit (NDK), JNI FFI Bridge, and Mobile Import-Free Execution  
> **Compiler & Toolchain:** PrismΞX (`rustc 1.101.0-dev`) + Android NDK Clang + Lean 4 / TeX / Lean  
> **Governance:** Closed Error Model (Rules R1–R10), Fail-Closed Local Enclave, Zero-Drift Arithmetic  
> **Status:** Production Specification & Architecture Implementation  

---

## 1. Executive Summary

**PrismNDK** implements the mobile native runtime layer of the **PrismEX Universe** for Android. As outlined in [`PrismNDK.md`](file:///home/citizen/Projects/PrismΛV/library/PrismNDK/PrismNDK.md), mobile environments introduce unique challenges: platform-specific floating-point drift, untrusted host OS APIs, aggressive memory reclaiming, and variable hardware architectures (`arm64-v8a`, `armeabi-v7a`, `x86_64`).

PrismNDK bridges Android applications (Kotlin/Java) to the PrismEX formal substrate via:
1. **Direct JNI Interface (`src/jni/`):** High-speed native invocation bypassing Android ART runtime overhead while enforcing strict memory boundaries.
2. **Local Enclave Authority:** Client-side fail-closed execution where actions, carrier attestations, and tool invocations must satisfy contractivity bounds ($r(\Lambda) \ge 1 - \epsilon$) before hitting the network.
3. **Exact Arithmetic:** Replacement of imprecise mobile float logic with deterministic 64.64 fixed-point arithmetic (`prismc_fixed128_t`) preventing false-positive security halts.

```mermaid
flowchart TD
    subgraph Android Host Application
        Kotlin["Android App (Kotlin / Jetpack Compose)"]
        JNIInterface["PrismNDK JNI Wrapper (org.prismex.ndk.PrismNative)"]
    end

    subgraph PrismNDK C/C++ Native Boundary
        JNI_Bridge["src/jni/prismndk_jni.c (JNI Bindings)"]
        Guard["src/core/prismndk_enclave.c (Local Safety Enclave)"]
        Headers["include/prismndk (C-ABI Headers)"]
    end

    subgraph PrismEX Formal Core
        RustCore["crates/prismndk-core (Rust Stage1 Compiled)"]
        LeanProof["proof/MobileInvariants.lean (Lean 4 Theorems)"]
        CarrierVerifier["κ-Carrier & Cryptographic Attestor"]
    end

    subgraph Artifact Delivery
        AAR["ARTIFACTS/prismndk-v0.1.0.aar"]
        SO["ARTIFACTS/libprismndk.so"]
    end

    Kotlin --> JNIInterface
    JNIInterface --> JNI_Bridge
    JNI_Bridge --> Headers
    Headers --> Guard
    Guard --> RustCore
    RustCore --> CarrierVerifier
    LeanProof --> Guard
    RustCore --> SO --> AAR
```

---

## 2. Architectural Dimensions

### 2.1. JNI Bridge & Memory Boundaries (`src/jni/`)
- Exported JNI methods under package `org.prismex.ndk`:
  - `nativeInit() -> Int`: Boots the local safety enclave.
  - `nativeVerifyCarrier(kappa: ByteArray, payload: ByteArray) -> Int`: Validates carrier integrity client-side.
  - `nativeCheckInvariant(stateHash: String) -> Boolean`: Determines whether local state is within bounds.
  - `nativeShutdown() -> Unit`: Wipes local enclave memory cleanly.
- Direct pointer validation: Null checks, array length verification, and automatic JNI local frame cleanup.

### 2.2. Offline-First Governance Enclave (`src/core/`)
- In accordance with [`PrismNDK.md`](file:///home/citizen/Projects/PrismΛV/library/PrismNDK/PrismNDK.md) §3:
  - If a proposed state transformation breaches mathematical contractivity ($r(\Lambda) \ge 1 - \epsilon$), the local kernel halts immediately on-device (`PRISMNDK_ERR_CONTRACTIVITY_VIOLATION`), refusing to dispatch to external Kubernetes cluster controllers.

### 2.3. Formal Mobile Verification (`proof/`)
- [`proof/MobileInvariants.lean`](file:///home/citizen/Projects/PrismΛV/library/PrismNDK/proof/MobileInvariants.lean): Proves that local mobile contractivity enforcement is sound and that JNI memory transfers are non-leaking.

---

## 3. Directory Layout

All production assets are located strictly under [`/home/citizen/Projects/PrismΛV/library/PrismNDK`](file:///home/citizen/Projects/PrismΛV/library/PrismNDK):

```
/home/citizen/Projects/PrismΛV/library/PrismNDK/
├── README.md                      # Production specification & implementation blueprint
├── PrismNDK.md                    # Core architecture design document
├── Makefile                       # Native compilation harness (Clang / PrismΞX)
├── env.sh                         # Toolchain environment configuration
├── docs/
│   └── adr/
│       └── ADR-0001-Android-NDK-Architecture.md # Architecture decision record
├── include/
│   └── prismndk/
│       ├── prismndk.h             # Umbrella header
│       ├── prismndk_types.h       # JNI types, result codes, error models
│       └── prismndk_enclave.h     # Mobile enclave contractivity interface
├── src/
│   ├── jni/
│   │   └── prismndk_jni.c         # JNI bridge implementations
│   └── core/
│       └── prismndk_enclave.c     # Contractivity & carrier verification logic
├── crates/
│   └── prismndk-core/             # Rust native core compiled with PrismΞX stage1
│       ├── Cargo.toml
│       └── src/lib.rs
├── proof/
│   └── MobileInvariants.lean      # Formal Lean 4 safety proofs
├── tests/
│   └── unit/
│       └── test_prismndk.c        # Native C unit tests
└── scripts/
    └── package_artifacts.py       # Universal packager into /home/citizen/Projects/ARTIFACTS
```
