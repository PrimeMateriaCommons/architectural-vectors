# `.av` Tooling Plan

## Overview

Tooling plan for the `.av` artifact family. Tools are planned (not yet executed).

## Relation to the Master

- `av-scan` = **typewriter** (Master §1.1, §9).
- `av-compile` / `av-gen` feed the **kernel compile → evidence crate** stage (Master §9).
- `av-sync` = **AV-adapter packaging → polyglot crate** (Master §9).
- `av.lock` is distinct from `manifest.json` (Master §4.1).
- `uor-addr` κ-label is distinct from `anchor_kappa` unless an ADR equates them (Master §4.1).
- The Rust execution phases are inside the Master (§3, §8), not a peer plan.
- **Implementation note:** the ADR-0005 fixed-point convention is complete locally — `prime-av-parser`, `prime-av-lockfile`, `prime-av-transport`, `gate-decide` (4+4+4+6 tests), and `record.sh` under `apps/.av/`; offline builds pass (Master §3.1). `av-scan`, `av-compile`, `av-gen`, and `av-sync` remain **Planned**; the completion of the ADR-0005 crates is the substrate they build on, not evidence that any tool in this plan is executed.
- ADR hygiene: no `prism`, `lexlean`, `prismpm`, or `.holo` references in any ADR.
- REA pass on `apps/.av`: endpoint reconciliation complete (19 classified; 7 of 8 named routes source-confirmed served; `/avmail/auth/verify` client-only). Results sit next to the `.av` tree (Master §3.2).

## Does not establish

- That the ADR-0005 crate completion means any tool in this plan is executed — all four tools remain Planned; the crates are their substrate.
- That local tests passing means CI is green — CI evidence is pending (Master §3.1).

**Preserved line:**

> **Current-chain verdict: `NOT_EVALUATED`.**

---

## Open items (boundary)

- `av-scan`, `av-compile`, `av-gen` remain **Planned**; `av-sync` is **partially implemented** (ADR-0009 Phase 3).
- ADR-0003 adapter declaration exists (`library/phase-mirror-mcp.av`); runtime exercise is ADR-0002 wiring, not evidenced.
- ADR-0005 crates are the substrate; they are not evidence any of the four tools is executed.
- P1-8 (cross-arch), P1-9 (image digest binding), schema oracle (Layer 2), compiled unit file / T2 tensor-correspondence (Layer 3) all remain open (Master §10).

**Current-chain verdict: `NOT_EVALUATED`.**
