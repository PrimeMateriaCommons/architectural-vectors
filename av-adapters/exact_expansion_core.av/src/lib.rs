//! # PrismEX Core Runtime (ADR-0176)
//!
//! Ground-truth execution, governance, and stability framework:
//! - PWEH four-field integrity recurrence and sequence monotonicity (`pweh`).
//! - Floating-point independent structure checker and PETC primes (`checker`).
//! - Stability and feasible set projection module (`stability`).
//! - Lie-algebraic commutator ensemble aggregator (`commutator`).
//! - Fail-closed execution gate and trace atom generator (`gate`).

#![forbid(unsafe_code)]

pub mod pweh;
pub mod checker;
pub mod stability;
pub mod projector;
pub mod commutator;
pub mod pmd;
pub mod gate;
pub mod pqc;

pub use pweh::{PwevhIntegrity, PwehError, is_prime, sha256, bind_step, hash_bind};
pub use checker::{PetcState, StructureError};
pub use stability::{StabilityWitness, StabilityError, SCALE, DEFAULT_EPSILON};
pub use projector::{PolicyProjector, ProjectorError, ProjectionRecord, DEFAULT_GAMMA_PPM};
pub use commutator::{LieOperator, AgentParticipant, AgentWeight, compute_ensemble_signal};
pub use pmd::{
    ActionableLever, ArtifactIngestion, DiagnosticReport, ExtractedContext, MappedTension,
    PmdEngine, PrecisionQuestion, SystemAxis, calculate_priority_score,
};
pub use gate::{
    ActuationResponse, ExecutionGate, GateVerdict, ProposalContext, ProposalPayload,
    StateTransition, TraceAtom,
};
pub use pqc::{PqcAlgorithm, PqcBackend, PqcSignedEnvelope, PortableLatticeBackend, get_pqc_backend};
