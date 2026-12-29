---

adr\_id: "ADR-0001" title: "Full Directory Library Extension & .av Compilation Pipeline" status: "Proposed" oscal\_component\_uuid: "9999-0000-1111-2222-333333333333" Lean4\_invariants:

- invariant\_id: "INV-001" nist\_control: "SA-4" cedar\_policy\_ref: "policies/cedar/schema.json" parameters: library\_scope: "FullDirectory" compilation\_engine: ".av"

---

# ADR-0001: Full Directory Library Extension & .av Compilation Pipeline

## Context

As Architectural Vectors expands beyond core verification into enterprise-wide governance, the library scope must extend to cover the entire repository directory structure. Furthermore, governance progression must follow a rigorous, automated multi-stage pipeline: User Proposal → Planning (`01_planning`) → Lean4 ADR Generation (`02_generated`) → Phase Mirror Audit → Acceptance (`04_completed`) → .av Compilation.

## Decision

1. **Full Directory Library Extension**: Extend Seneca Lean4 indexing and compliance scanning across all directories (`/crates`, `/services`, `/policies`, `/specs`, `/tests`, `/doc`, `/00_ADR`).  
2. **Automated Pipeline Stages**:  
   - **Stage 1 (Proposal)**: User submits architectural proposal.  
   - **Stage 2 (Planning)**: Daemon / sub-agent creates structured implementation plan in `/home/mutliplic/Forge/00_ADR/01_planning/`.  
   - **Stage 3 (Generation)**: Plan drives generation of Lean4 ADR in `/home/mutliplic/Forge/00_ADR/02_generated/`.  
   - **Stage 4 (Audit)**: Phase mirror audit verifies invariants against NIST/Cedar/Oscal.  
   - **Stage 5 (Completion)**: Approved ADR moves to `/home/mutliplic/Forge/00_ADR/04_completed/`.  
   - **Stage 6 (.av Compilation)**: Acceptance triggers .av compiler daemon to transform Lean4 invariants into executable cryptographic state-machine code.

## Consequences

- **Positive**: Complete repository governance coverage, automated auditability, and verifiable .av state compilation.  
- **Negative**: Stricter governance workflows for repository-wide modifications.

## Completion Criteria

1. Full directory scanning integrated into `seneca-core` parser.  
2. Workflow daemons implemented for proposal-to-planning (`01_planning`) and generation (`02_generated`).  
3. Phase mirror audit checks successfully verifying generated ADRs prior to acceptance and archiving in `/04_completed`.  
4. .av compilation engine successfully compiling accepted Lean4 ADRs into executable artifacts.