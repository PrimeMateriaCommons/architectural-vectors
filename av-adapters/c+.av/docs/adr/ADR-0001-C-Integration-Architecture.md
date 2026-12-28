# ADR-0001: Architecture Decision Record for C Language Subsystem Integration

## Metadata
* **Status:** Accepted
* **Date:** 2026-11-01
* **Author:** PrismEX Workbench Architecture & Automation
* **Deciders:** PrismEX Steering Committee, Language Systems Architecture
* **Location:** `/home/citizen/Projects/PrismΛV/library/PrismC/docs/adr/ADR-0001-C-Integration-Architecture.md`
* **Target:** `/home/citizen/Projects/PrismΛV/library/PrismC`
* **Complies with:** Rules R1–R10 (SPEC.md §27.2 / AGENTS.md)

---

## 1. Context and Problem Statement

The **PrismEX Universe** incorporates formal theorem proving (Lean 4, TeX / Lean), rust-based invariant engines (PrismΞX, UOR-ADDR, PrismKUBE), and cryptographic ledger verification. 

While high-level correctness is proven in Lean and Rust, interacting with low-level kernel interfaces, specialized hardware accelerators (SIMD, GPU, quantum coprocessors), and operating system syscalls requires a fast, native C layer. However, unconstrained C introduces vulnerabilities such as memory safety issues, undefined behavior, arbitrary pointers, and unchecked side effects that could violate the closed guarantees of the PrismEX system.

We require a formalized, bounded architecture for integrating C into PrismEX such that:
1. All C production code is localized within `/home/citizen/Projects/PrismΛV/library/PrismC`.
2. Memory safety and pointer bounds are strictly governed and bounded.
3. Errors conform to the PrismEX closed error model (R5).
4. The C layer seamlessly interoperates with both Lean 4 and Rust (PrismΞX) without opaque bypasses (R8).

---

## 2. Decision Drivers

* **Performance & Portability:** Native execution speed on x86_64 and aarch64, standard C11/C23 compatibility, and minimal runtime footprint.
* **Formal Bounded Safety:** Prevention of memory corruption, buffer overflows, and double-frees through arena allocation and static bounded model checking (CBMC / Frama-C).
* **Deterministic ABI Interoperability:** Clean, C-compatible binary interfaces for Lean 4 (`extern "C"`) and Rust (`extern "C"` FFI).
* **Workspace Isolation:** Confinement of all production code, headers, proof bridges, and build scripts inside `/home/citizen/Projects/PrismΛV/library/PrismC`.

---

## 3. Considered Options

1. **Option A: Unconstrained Native C with Direct libc Malloc**
   - *Pros:* Easy to write, standard POSIX code.
   - *Cons:* High risk of memory leaks, buffer overruns, undiagnosed segfaults. Violates Rules R5 and R8.
2. **Option B: Restricting Native Code Solely to Rust**
   - *Pros:* Memory safety guaranteed by Rust borrow checker.
   - *Cons:* Precludes direct C hardware acceleration, complicates direct POSIX/C library embedding, and limits interoperability with external C ecosystems.
3. **Option C (Chosen): Formally Attested, Arena-Bounded C Subsystem (`PrismC`)**
   - *Pros:* Retains raw native performance while enforcing memory boundaries via region/arena allocation, closed diagnostic status codes, Lean 4 proof verification, and strict sanitizer gates.
   - *Cons:* Requires discipline in adhering to the `prismc_arena_t` allocation model and explicit error returns.

---

## 4. Decision Outcome

We choose **Option C: Formally Attested, Arena-Bounded C Subsystem (`PrismC`)**.

### Key Architectural Commitments:

1. **Physical Containment:**
   All production code, headers, build definitions, tests, and documentation are strictly confined to `/home/citizen/Projects/PrismΛV/library/PrismC`.
2. **Memory Model (`prismc_arena_t`):**
   Raw calls to `malloc()`, `calloc()`, `realloc()`, and `free()` are forbidden in production code. All dynamic memory must be allocated from an explicit, bounded `prismc_arena_t`. Arenas are allocated with hard caps and wiped cleanly at scope exits.
3. **Closed Error Model:**
   Functions return `prismc_result_t` (an integer enum matching the closed diagnostic registry). Failures never crash or panic; they return structured error codes mapped to user-facing diagnostic codes.
4. **Dual FFI Integration:**
   - **Lean 4:** Exported C functions follow Lean 4 ABI (`lean_object*` boxing and reference-counting contracts).
   - **Rust / PrismΞX:** C headers and library artifacts (`libprismc.a`, `libprismc.so`) link cleanly with Rust `bindgen` or explicit `extern "C"` blocks.
5. **Verification Oracle:**
   The C subsystem must pass:
   - Zero errors under `clang -Wall -Wextra -Werror -pedantic`.
   - Zero memory leaks and zero undefined behaviors under ASan and UBSan.
   - Lean formal invariant verification via `proof/CInvariants.lean`.

---

## 5. Consequences

### Positive:
* Provides a secure, lightning-fast native substrate for PrismEX workloads.
* Bridges Lean 4 and Rust with a standardized C-ABI interface.
* Eliminates buffer overflows and uncontrolled pointer arithmetic through bounded arenas and static analysis.
* Conforms completely to SPEC.md §27.2 and repository governance rules.

### Negative / Trade-offs:
* Developers must manage arena lifetimes rather than relying on arbitrary heap allocation.
* Additional CI pipeline steps required for C compilation and sanitizer passes.

---

## 6. Implementation Timeline

* **Milestone 1:** Directory hierarchy, headers, types, and build scripts.
* **Milestone 2:** `prismc_arena` and `prismc_error` core implementation.
* **Milestone 3:** Lean 4 and Rust FFI shims.
* **Milestone 4:** Lean invariant proofs and CBMC verification harnesses.
* **Milestone 5:** Deployment of release artifacts (`libprismc.a`, `libprismc.so`, SDK bundle) into `/home/citizen/Projects/ARTIFACTS`.
