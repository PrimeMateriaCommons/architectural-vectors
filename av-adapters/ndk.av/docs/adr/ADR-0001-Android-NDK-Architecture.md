# ADR-0001: Android Native Development Kit (NDK) & JNI Subsystem Architecture

## Metadata
* **Status:** Accepted
* **Date:** 2026-11-01
* **Author:** PrismEX Workbench Architecture & Mobile Systems
* **Deciders:** PrismEX Steering Committee, Mobile Native Systems
* **Location:** `/home/citizen/Projects/PrismΛV/library/PrismNDK/docs/adr/ADR-0001-Android-NDK-Architecture.md`
* **Target:** `/home/citizen/Projects/PrismΛV/library/PrismNDK`
* **Complies with:** Rules R1–R10 (SPEC.md §27.2 / AGENTS.md)

---

## 1. Context and Problem Statement

Mobile Android applications within the **PrismEX Universe** require on-device access to verified formal state machines, cryptographic carrier evaluation, and zero-drift contractivity calculations.

However, standard Android execution relies on the Android Runtime (ART) with non-deterministic Garbage Collection pauses, variable floating-point behavior across ARM/x86 architectures, and high susceptibility to host compromise if untrusted native libraries are allowed unrestricted system calls.

We require an Android Native Development Kit (NDK) module that:
1. Houses all production code inside `/home/citizen/Projects/PrismΛV/library/PrismNDK`.
2. Exposes deterministic C/Rust logic directly to Kotlin/Java via high-speed JNI.
3. Enforces the closed error model (Rule R5) with zero unhandled panics or crashes.
4. Performs client-side offline-first contractivity verification before communicating with remote Kubernetes cluster admission controllers (`PrismKUBE`).

---

## 2. Decision Outcome

We adopt **PrismNDK**: A formally attested, JNI-bridged native mobile subsystem.

### Key Architectural Standards:
1. **Physical Isolation:** Code and build artifacts are contained in `/home/citizen/Projects/PrismΛV/library/PrismNDK`.
2. **JNI Calling Convention:** Native methods map to standard Java types (`jbyteArray`, `jstring`, `jint`, `jboolean`), with JNI local references managed and freed to prevent memory leakage across app lifecycles.
3. **Deterministic Arithmetic:** Exact 64.64 fixed-point operations replace native IEEE-754 floats for contractivity calculations.
4. **Toolchain Integration:** Native components compile cleanly via the PrismΞX toolchain (`rustc 1.101.0-dev`) and Clang, publishing `.so` and `.a` libraries to `/home/citizen/Projects/ARTIFACTS`.
