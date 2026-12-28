# ADR-0001: Integration of .NET (`PrismNET`) with PrismEx / PrismΞX

## Status
Accepted

## Context
Enterprise architectures relying on .NET (C# / F#) require high throughput and rich library support, but managed runtimes introduce garbage collection pauses, potential type unsafety during unmanaged interoperability, and floating-point/decimal truncation drift in long-running financial ledgers. To achieve **Lawfulness-by-Construction**, .NET applications must be governed by the PrismEX execution firewall and Rust process law.

## Decision
1. **Isolated Production Scope**: All PrismNET components, C#/F# solution files, NativeAOT bindings, and xUnit test suites shall reside within `/home/citizen/Projects/PrismΛV/library/PrismNET`.
2. **Dual-Jurisdictional Partitioning**:
   - *Process Law (Rust)*: Governs schemas, OSCAL controls, and 4-rung claim ladders.
   - *Dynamical Law (PrismEX)*: Enforces Banach contraction, spectral radius limits ($r(\Lambda) < 1 - \epsilon$), and exact rational multiplicity conservation.
3. **CLR as I/O Router, PrismEX as Law**: ASP.NET Core controllers handle HTTP routing and API presentations; all core state mutations execute inside sandboxed WebAssembly (`guest/core-wasm@1`) or native Rust kernels.
4. **Exact Rational Arithmetic**: Replace standard `decimal` or `double` representations in core business calculations with `Rational64` representation.
5. **Fail-Closed Governance**: Any contractivity violation or spectral radius breach triggers an immediate execution halt (`SIG_GOV_KILL`) prior to database persistence.

## Consequences
- **Positive**: Combines .NET's enterprise-grade ecosystem and high-performance JIT/AOT capabilities with uncompromised mathematical security, non-repudiable audit trails, and zero state drift.
- **Negative/Tradeoff**: Added architectural latency for CLR-to-WASM FFI boundary crossings during request processing.
- **Compliance**: Fully compliant with the PrismΞX Ξ-Constitution and content-addressed verification pipelines.
