# ADR-0003: `phase-mirror-mcp` Runtime Library Adapter

- **Status:** Proposed
- **Date:** 2026-12-14
- **Deciders:** Sovereign Stack / `.av` Architecture
- **Extends:** [ADR-0002-tri-state-verdict-and-kuramoto-verification.md](file:///run/media/multiplic/AGI/prismagi/mount/PIRTM/prime-forge/apps/.av/contracts/ADR-0002-tri-state-verdict-and-kuramoto-verification.md)
- **Chain Verdict:** `NOT_EVALUATED`

---

## 1. Context and Problem Statement

`library/manifest.json` registers `phase-mirror-mcp` as a runtime component, and `scripts/audit.sh` fails closed because `library/phase-mirror-mcp.av` is absent. Under the four-axis model (`What`, `Where`, `How`, `Where-it-runs`), `phase-mirror-mcp` is an MCP runtime adapter on the `Where-it-runs` axis, not a governance contract.

---

## 2. Decision

1. **Create `library/phase-mirror-mcp.av`** using `av/component/v1` with an explicit `adapter` boundary declaration (`host_runtime`, `bot_budget`, `boundary`, `sandbox`, `fail_closed`).
2. **Keep `contracts/` vs `library/` separation:** `phase-mirror-mcp.av` lives in `library/` as a runtime channel; its ADR and implementation plan live in `contracts/` and are registered in `contracts/manifest.json`.
3. **Fail-closed boundary:** Missing runtime or invalid tool-call arguments fail closed with no host fallback.

---

## 3. Consequences

- Resolves the `library/manifest.json` fail-closed audit blocker without weakening `scripts/audit.sh`.
- Declares `phase-mirror-mcp`'s host surface explicitly alongside `prime-server.av`.

---

## 4. MVP SDK Contract & Parity

1. **`cone_state` Error Surface:** MCP tool errors (`av check`, `av build`, `av run`) **MUST** return `cone_state` and `parameter` rather than generic error strings.
2. **Pinned Contract:** The MVP SDK pins tool names, argument schemas, and the `cone_state` + `parameter` error format.
3. **CLI / MCP Surface & Content Parity (5-Step Test):** `av-cli` and `phase-mirror-mcp` target the same Lean 4 / LexLean kernel. Parity is verified in 5 steps: (1) pin `claim_kappa` on the claim file, (2) run `av check --file <claim> --json`, (3) invoke `av_check_artifact` via MCP, (4) assert field-by-field equality of `{cone_state, parameter, cone, method, claim_kappa}`, and (5) assert surface presence of all five field names in the MCP response.
4. **Distribution:** `.av` packaging (`library/phase-mirror-mcp.av`) is the sovereign distribution path (conventional npm packaging is secondary).

5. **Harness Scope:** Parity covers the four `.av` tools (`av_list_library`, `av_check_artifact`, `av_execute_channel`, `av_audit`); the harness's other toolsets are capability, not verdict.

6. **Parity Coverage Scope:** Parity covers the four fixture outcome classes (schema); real-tool parity covers `unattempted` until Lean run is wired into `av-sdk check`.
