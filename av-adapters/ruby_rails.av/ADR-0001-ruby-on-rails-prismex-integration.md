# ADR-0001: Integration of Ruby on Rails (`PrismRR`) with PrismEx / PrismΞX

## Status
Accepted

## Context
Deploying dynamic, interpreted frameworks like Ruby on Rails in mission-critical environments introduces risks of runtime type instability, IEEE 754 floating-point drift, unverified state transitions, and bypassable authorization callbacks. To achieve **Lawfulness-by-Construction**, Rails must be governed by the PrismEX execution firewall and Rust process law.

## Decision
1. **Isolated Production Scope**: All PrismRR components, Rails engine code, WASM bindings, and RSpec test suites shall reside within `/home/citizen/Projects/PrismΛV/library/PrismRR`.
2. **Dual-Jurisdictional Partitioning**:
   - *Process Law (Rust)*: Governs schemas, OSCAL controls, and 4-rung claim ladders.
   - *Dynamical Law (PrismEX)*: Enforces Banach contraction, spectral radius limits ($r(\Lambda) < 1 - \epsilon$), and exact rational multiplicity conservation.
3. **Rails as I/O Router, PrismEX as Law**: Rails controllers handle HTTP routing and view presentation; all core state mutations execute inside sandboxed WebAssembly (`guest/core-wasm@1`) or native Rust kernels.
4. **Exact Rational Arithmetic**: Replace IEEE 754 floats in core business calculations with `Rational64` representation.
5. **Fail-Closed Governance**: Any contractivity violation or spectral radius breach triggers an immediate execution halt (`SIG_GOV_KILL`) prior to database persistence.

## Consequences
- **Positive**: Combines Ruby on Rails' unmatched development speed and ecosystem richness with uncompromising mathematical security, non-repudiable audit trails, and zero state drift.
- **Negative/Tradeoff**: Added architectural latency for FFI WASM boundary crossings during HTTP request handling.
- **Compliance**: Fully compliant with the PrismΞX Ξ-Constitution and content-addressed verification pipelines.
