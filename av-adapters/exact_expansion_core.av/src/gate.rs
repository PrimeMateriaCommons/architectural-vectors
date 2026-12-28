//! # Fail-Closed Execution Gate (ADR-0176 PX5)
//!
//! Provides the primary authorization boundary regulating tool execution and state mutation.
//! Endpoint contract: `POST /v1/prismex/actuate`.
//! Evaluates incoming proposals under binary criteria:
//! - HTTP 200 OK: all invariants hold, certificate matches, and q' <= 1 - epsilon.
//! - HTTP 409 LawfulnessViolation: certificate failure, policy breach, or contractivity violation.
//! - HTTP 403 Forbidden: hard kill latch tripped (SIG_GOV_KILL).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use crate::checker::PetcState;
use crate::pweh::sha256;
use crate::stability::StabilityWitness;

/// State transition details in incoming execution proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTransition {
    pub operator: String,
    pub target_component: String,
    pub action_vector: Vec<u64>,
}

/// Context metadata accompanying execution proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalContext {
    pub user_id: String,
    pub timestamp: String,
}

/// Incoming proposal payload for `POST /v1/prismex/actuate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalPayload {
    pub proposal_id: String,
    pub state_transition: StateTransition,
    pub context: ProposalContext,
}

/// Immutable Trace Atom emitted upon state proposal evaluation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraceAtom {
    pub atom_id: String,
    pub certificate_c: String,
    pub non_commutation_budget_eta: f64,
    pub degradation_g_eta: f64,
    pub pre_projection_witness_q: f64,
    pub post_projection_witness_q_prime: f64,
    pub stability_margin_epsilon: f64,
    pub status: String,
    pub canonical_hash: String,
}

/// Actuation response returned by the Execution Gate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActuationResponse {
    pub status_code: u16,
    pub message: String,
    pub trace_atom: TraceAtom,
}

/// Zero-allocation Tier L0 fast-path interlock verdict (sub-100ns).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateVerdict {
    Permit,
    RejectCertificate,
    RejectContractivity,
    RejectBudgetExhausted,
    HaltedKilled,
}

/// Execution Gate Controller.
pub struct ExecutionGate {
    pub max_budget_eta: f64,
    pub current_budget_eta: f64,
    pub is_killed: bool,
}

impl ExecutionGate {
    pub fn new(max_budget_eta: f64) -> Self {
        Self {
            max_budget_eta,
            current_budget_eta: 0.0,
            is_killed: false,
        }
    }

    /// Zero-allocation Tier L0 binary interlock check (sub-100ns).
    #[inline(always)]
    pub fn fast_path_check(
        &self,
        petc_state: &PetcState,
        stability: &StabilityWitness,
        is_commutative: bool,
        budget_increment: f64,
    ) -> GateVerdict {
        if self.is_killed {
            return GateVerdict::HaltedKilled;
        }
        if !petc_state.satisfies_qlm_filter() {
            return GateVerdict::RejectCertificate;
        }
        if !is_commutative && (self.current_budget_eta + budget_increment > self.max_budget_eta) {
            return GateVerdict::RejectBudgetExhausted;
        }
        if !stability.is_contractive {
            return GateVerdict::RejectContractivity;
        }
        GateVerdict::Permit
    }

    /// Process proposal transition through the fail-closed gate.
    pub fn actuate(
        &mut self,
        proposal: &ProposalPayload,
        petc_state: &PetcState,
        stability: &StabilityWitness,
        is_commutative: bool,
        budget_increment: f64,
    ) -> ActuationResponse {
        if self.is_killed {
            return ActuationResponse {
                status_code: 403,
                message: "SIG_GOV_KILL: Gate permanently halted".to_string(),
                trace_atom: self.emit_atom(proposal, "HALTED_KILLED", 0.0, 0.0, stability, "KILLED"),
            };
        }

        // 1. Structure Certificate check
        let cert = match petc_state.generate_certificate() {
            Ok(c) => c,
            Err(e) => {
                return ActuationResponse {
                    status_code: 409,
                    message: format!("LawfulnessViolation: invalid structure certificate: {e}"),
                    trace_atom: self.emit_atom(proposal, "INVALID_CERT", 0.0, 0.0, stability, "REJECTED"),
                };
            }
        };

        // 2. Policy Projection & Non-Commutation Budget
        let (eta, g_eta) = if is_commutative {
            (self.current_budget_eta, 0.0)
        } else {
            let next_eta = self.current_budget_eta + budget_increment;
            let penalty = next_eta * 0.15; // deterministic degradation penalty
            if next_eta > self.max_budget_eta {
                self.is_killed = true;
                return ActuationResponse {
                    status_code: 409,
                    message: format!("LawfulnessViolation: budget exhausted (eta={next_eta} > max={})", self.max_budget_eta),
                    trace_atom: self.emit_atom(proposal, &cert, next_eta, penalty, stability, "BUDGET_EXHAUSTED"),
                };
            }
            self.current_budget_eta = next_eta;
            (next_eta, penalty)
        };

        // 3. Stability check: post-projection witness must satisfy q' <= threshold
        if !stability.is_contractive {
            return ActuationResponse {
                status_code: 409,
                message: "LawfulnessViolation: contraction condition violated".to_string(),
                trace_atom: self.emit_atom(proposal, &cert, eta, g_eta, stability, "EXPANSIVE_REJECTED"),
            };
        }

        // 4. Authorized HTTP 200 OK
        let atom = self.emit_atom(proposal, &cert, eta, g_eta, stability, "APPROVED");
        ActuationResponse {
            status_code: 200,
            message: "Actuation authorized".to_string(),
            trace_atom: atom,
        }
    }

    fn emit_atom(
        &self,
        proposal: &ProposalPayload,
        cert: &str,
        eta: f64,
        g_eta: f64,
        stability: &StabilityWitness,
        status: &str,
    ) -> TraceAtom {
        let q_pre = (stability.pre_witness_q as f64) / 1_000_000.0;
        let q_post = (stability.post_witness_q_prime as f64) / 1_000_000.0;
        let eps = (stability.epsilon as f64) / 1_000_000.0;

        let preimage = format!(
            "{}:{}:{}:{}:{}:{}",
            proposal.proposal_id, cert, eta, g_eta, q_post, status
        );
        let digest = sha256(preimage.as_bytes());
        let hex_hash = hex_encode(&digest);

        TraceAtom {
            atom_id: format!("atom_{}", &hex_hash[..12]),
            certificate_c: cert.to_string(),
            non_commutation_budget_eta: eta,
            degradation_g_eta: g_eta,
            pre_projection_witness_q: q_pre,
            post_projection_witness_q_prime: q_post,
            stability_margin_epsilon: eps,
            status: status.to_string(),
            canonical_hash: hex_hash,
        }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execution_gate_authorizes_lawful_proposal() {
        let mut gate = ExecutionGate::new(0.5);
        let proposal = ProposalPayload {
            proposal_id: "prop_001".to_string(),
            state_transition: StateTransition {
                operator: "Xi_update".to_string(),
                target_component: "ux_engine".to_string(),
                action_vector: vec![2, 3, 5],
            },
            context: ProposalContext {
                user_id: "usr_100".to_string(),
                timestamp: "2026-10-19T16:00:00Z".to_string(),
            },
        };

        let state = PetcState::new(vec![2, 3, 5], vec![1, 1, 1]).unwrap();
        let stability = StabilityWitness::evaluate(400_000, 200_000, 300_000, 50_000).unwrap();

        let resp = gate.actuate(&proposal, &state, &stability, true, 0.0);
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.trace_atom.status, "APPROVED");
    }

    #[test]
    fn execution_gate_rejects_budget_exhaustion() {
        let mut gate = ExecutionGate::new(0.1);
        let proposal = ProposalPayload {
            proposal_id: "prop_002".to_string(),
            state_transition: StateTransition {
                operator: "Xi_update".to_string(),
                target_component: "db_writer".to_string(),
                action_vector: vec![2, 3],
            },
            context: ProposalContext {
                user_id: "usr_100".to_string(),
                timestamp: "2026-10-19T16:00:00Z".to_string(),
            },
        };

        let state = PetcState::new(vec![2, 3], vec![1, 1]).unwrap();
        let stability = StabilityWitness::evaluate(400_000, 200_000, 300_000, 50_000).unwrap();

        // Increment of 0.15 exceeds max 0.10
        let resp = gate.actuate(&proposal, &state, &stability, false, 0.15);
        assert_eq!(resp.status_code, 409);
        assert!(gate.is_killed);

        // Subsequent actuation trips SIG_GOV_KILL HTTP 403
        let resp2 = gate.actuate(&proposal, &state, &stability, true, 0.0);
        assert_eq!(resp2.status_code, 403);
    }
}
