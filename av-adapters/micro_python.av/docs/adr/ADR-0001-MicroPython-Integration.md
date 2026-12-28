# ADR-0001: Architectural Integration of MicroPython into the PrismEX Universe

## Metadata
* **Status:** Accepted
* **Date:** 2026-11-01
* **Author:** PrismEX Workbench Architecture & Automation
* **Deciders:** PrismEX Steering Committee, Embedded Systems & Edge Architecture
* **Location:** `/home/citizen/Projects/PrismΛV/library/PrismMP/docs/adr/ADR-0001-MicroPython-Integration.md`
* **Target:** `/home/citizen/Projects/PrismΛV/library/PrismMP`
* **Complies with:** Rules R1–R10 (SPEC.md §27.2 / AGENTS.md)

---

## 1. Context and Problem Statement

The **PrismEX Universe** provides mathematical guarantees and formal verification across multiple languages and runtime environments (Lean 4, Rust, C, WebAssembly, and full Python).

However, modern cyber-physical systems, edge devices, IoT nodes, embedded satellites, and coprocessors frequently cannot execute standard CPython (due to its multi-megabyte binary footprint, high dynamic memory demands, and lack of deterministic execution guarantees). At the same time, developing raw bare-metal firmware in pure C for every small edge task reduces developer velocity and increases safety risks.

We require an embedded dynamic script runtime that:
1. Operates within tight memory constraints (<64 KB RAM, small code footprint).
2. Keeps all production code and artifacts strictly contained in `/home/citizen/Projects/PrismΛV/library/PrismMP`.
3. Adheres to the PrismEX closed error model (Rule R5) with zero unbounded panics.
4. Exposes native PrismEX invariants (κ-carrier verification, 256-bit hashing, fixed-point math) directly to Python scripts.

---

## 2. Decision Drivers

* **Footprint & Efficiency:** High code density, low RAM consumption, and sub-millisecond VM boot time.
* **Memory Safety & Bounded Allocation:** Static heap allocation preventing operating system heap corruption or memory exhaustion.
* **Formal Verifiability:** Capability to mathematically specify and verify VM bounds in Lean 4.
* **Unified Workspace Governance:** Seamless compilation via PrismΞX and packaging into `/home/citizen/Projects/ARTIFACTS`.

---

## 3. Considered Options

1. **Option A: Full CPython Minimal Embedded Subsystem**
   - *Pros:* 100% Python 3 compatibility.
   - *Cons:* Heavy RAM footprint (>10 MB), complex dynamic shared library dependencies, unsuitable for embedded edge nodes.
2. **Option B: Pure Rust WASM Interpreter on Edge**
   - *Pros:* High safety, native Rust ecosystem.
   - *Cons:* Slower execution on tiny MCUs lacking JIT/WASM runtime acceleration; difficult for field technicians needing quick dynamic scripting.
3. **Option C (Chosen): Customized, Formally Bounded MicroPython Subsystem (`PrismMP`)**
   - *Pros:* Lightweight (<100 KB binary, <64 KB RAM), full Python syntax, easily extensible with native C modules (`modprismmp`), and verifiable with Lean 4 theorems.
   - *Cons:* Subsets the standard library (no large scientific packages out of the box).

---

## 4. Decision Outcome

We choose **Option C: Customized, Formally Bounded MicroPython Subsystem (`PrismMP`)**.

### Architectural Directives:

1. **Storage & Production Confinement:**
   All production code, headers, port definitions, tests, and build scripts are confined to `/home/citizen/Projects/PrismΛV/library/PrismMP`.
2. **Deterministic Heap Architecture:**
   The VM operates using a pre-allocated static byte pool (`prismmp_heap_t`). Dynamic OS memory calls (`malloc`/`free`) during script execution are strictly prohibited.
3. **Native Module Extension (`modprismmp`):**
   The embedded interpreter embeds a built-in module `prismmp` allowing scripts to invoke native carrier verification and hash algorithms implemented in `PrismC`.
4. **Closed Diagnostic Protocol:**
   Runtime failures are caught and surfaced via `prismmp_result_t` status codes conforming to Rule R5.
5. **Lean 4 Proof Reflection:**
   Formal memory invariants and evaluation termination models are proved in `proof/EdgeInvariants.lean`.

---

## 5. Consequences

### Positive:
* Extends the PrismEX developer experience to embedded and resource-limited edge hardware.
* Guarantees zero heap fragmentation through static memory containment.
* Allows verifiable edge nodes to participate in cluster consensus and proof attestation.
* Completely aligns with repository rules R1–R10.

### Negative / Trade-offs:
* MicroPython scripts must operate within the memory limits of the bounded pool.
* Certain Python 3 dynamic features (e.g., unlimited recursion, huge integer bignums) are constrained by default.
