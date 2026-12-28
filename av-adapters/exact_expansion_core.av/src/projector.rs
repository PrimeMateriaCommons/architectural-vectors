//! # Policy Projector & Non-Commutation Budget (ADR-0176 PX3)
//!
//! Applies system operational policies and regulatory constraints to state mutations.
//! Implements dual execution paths:
//! - Commutative ($P \Xi = \Xi P$): zero margin degradation ($g(\eta) = 0$).
//! - Non-commutative ($P \Xi \neq \Xi P$): logs budget consumption $\Delta \eta$ and calculates
//!   monotone margin degradation penalty $g(\eta) = \gamma \cdot \eta$.
//! Fails closed upon budget exhaustion ($\eta > \eta_{\max}$).

#![forbid(unsafe_code)]

use crate::stability::SCALE;

/// Default degradation coefficient `\gamma = 0.15` in fixed-point scale (`150_000`).
pub const DEFAULT_GAMMA_PPM: u64 = 150_000;

/// Projector errors enforcing fail-closed governance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectorError {
    BudgetExhausted { attempted_eta: u64, max_budget_eta: u64 },
    HaltedPermanently,
    ArithmeticOverflow,
}

impl std::fmt::Display for ProjectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectorError::BudgetExhausted { attempted_eta, max_budget_eta } => {
                write!(
                    f,
                    "Policy breach: non-commutation budget exhausted (attempted {attempted_eta} > max {max_budget_eta})"
                )
            }
            ProjectorError::HaltedPermanently => {
                write!(f, "SIG_GOV_KILL: Policy projector is permanently halted")
            }
            ProjectorError::ArithmeticOverflow => {
                write!(f, "Arithmetic overflow during budget projection")
            }
        }
    }
}

impl std::error::Error for ProjectorError {}

/// Record of an evaluated policy projection step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionRecord {
    pub is_commutative: bool,
    pub delta_eta: u64,
    pub accumulated_eta: u64,
    pub degradation_penalty: u64,
    pub effective_margin: u64,
}

/// Policy Projector state controller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyProjector {
    pub max_budget_eta: u64,
    pub current_budget_eta: u64,
    pub gamma_ppm: u64,
    pub is_halted: bool,
}

impl PolicyProjector {
    /// Create a new policy projector with given max budget and penalty coefficient.
    pub fn new(max_budget_eta: u64, gamma_ppm: u64) -> Self {
        Self {
            max_budget_eta,
            current_budget_eta: 0,
            gamma_ppm,
            is_halted: false,
        }
    }

    /// Calculate degradation penalty $g(\eta) = (\gamma \cdot \eta) / \text{SCALE}$.
    pub fn calculate_degradation(&self, eta: u64) -> Result<u64, ProjectorError> {
        let mul = (eta as u128)
            .checked_mul(self.gamma_ppm as u128)
            .ok_or(ProjectorError::ArithmeticOverflow)?;
        let penalty = mul / (SCALE as u128);
        u64::try_from(penalty).map_err(|_| ProjectorError::ArithmeticOverflow)
    }

    /// Evaluate an incoming state mutation under the policy projection rule.
    pub fn evaluate(
        &mut self,
        is_commutative: bool,
        delta_eta: u64,
        base_margin: u64,
    ) -> Result<ProjectionRecord, ProjectorError> {
        if self.is_halted {
            return Err(ProjectorError::HaltedPermanently);
        }

        if is_commutative {
            // Commutative path: zero budget consumed, zero degradation penalty
            return Ok(ProjectionRecord {
                is_commutative: true,
                delta_eta: 0,
                accumulated_eta: self.current_budget_eta,
                degradation_penalty: 0,
                effective_margin: base_margin,
            });
        }

        // Non-commutative path: consume delta_eta
        let next_eta = self
            .current_budget_eta
            .checked_add(delta_eta)
            .ok_or(ProjectorError::ArithmeticOverflow)?;

        if next_eta > self.max_budget_eta {
            self.is_halted = true;
            return Err(ProjectorError::BudgetExhausted {
                attempted_eta: next_eta,
                max_budget_eta: self.max_budget_eta,
            });
        }

        let penalty = self.calculate_degradation(next_eta)?;
        let effective_margin = base_margin.saturating_sub(penalty);

        self.current_budget_eta = next_eta;

        Ok(ProjectionRecord {
            is_commutative: false,
            delta_eta,
            accumulated_eta: next_eta,
            degradation_penalty: penalty,
            effective_margin,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commutative_step_preserves_margin_and_budget() {
        let mut proj = PolicyProjector::new(100_000, DEFAULT_GAMMA_PPM);
        let record = proj.evaluate(true, 50_000, 50_000).expect("commutative evaluation should succeed");

        assert!(record.is_commutative);
        assert_eq!(record.delta_eta, 0);
        assert_eq!(record.accumulated_eta, 0);
        assert_eq!(record.degradation_penalty, 0);
        assert_eq!(record.effective_margin, 50_000);
        assert_eq!(proj.current_budget_eta, 0);
        assert!(!proj.is_halted);
    }

    #[test]
    fn noncommutative_step_degrades_margin_monotonically() {
        let mut proj = PolicyProjector::new(100_000, DEFAULT_GAMMA_PPM);
        let r1 = proj.evaluate(false, 20_000, 50_000).expect("step 1 within budget");

        assert!(!r1.is_commutative);
        assert_eq!(r1.accumulated_eta, 20_000);
        // penalty = 20_000 * 150_000 / 1_000_000 = 3_000
        assert_eq!(r1.degradation_penalty, 3_000);
        assert_eq!(r1.effective_margin, 47_000);

        let r2 = proj.evaluate(false, 30_000, 50_000).expect("step 2 within budget");
        assert_eq!(r2.accumulated_eta, 50_000);
        // penalty = 50_000 * 150_000 / 1_000_000 = 7_500
        assert_eq!(r2.degradation_penalty, 7_500);
        assert_eq!(r2.effective_margin, 42_500);
        assert!(r2.effective_margin < r1.effective_margin);
    }

    #[test]
    fn budget_exhaustion_halts_permanently_fail_closed() {
        let mut proj = PolicyProjector::new(50_000, DEFAULT_GAMMA_PPM);
        let _ = proj.evaluate(false, 40_000, 50_000).expect("under budget");

        let err = proj.evaluate(false, 20_000, 50_000).expect_err("should exhaust budget");
        assert_eq!(
            err,
            ProjectorError::BudgetExhausted {
                attempted_eta: 60_000,
                max_budget_eta: 50_000,
            }
        );
        assert!(proj.is_halted);

        // Subsequent call must fail immediately
        let subsequent = proj.evaluate(true, 0, 50_000).expect_err("halted projector rejects everything");
        assert_eq!(subsequent, ProjectorError::HaltedPermanently);
    }

    #[test]
    fn overflow_fails_closed() {
        let mut proj = PolicyProjector::new(u64::MAX, DEFAULT_GAMMA_PPM);
        let _ = proj.evaluate(false, 10, 50_000).expect("nominal");

        let err = proj.evaluate(false, u64::MAX, 50_000).expect_err("overflow must fail closed");
        assert_eq!(err, ProjectorError::ArithmeticOverflow);
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    fn budget_exhaustion_never_commits() {
        let max_budget: u64 = kani::any();
        kani::assume(max_budget > 0 && max_budget <= 1_000_000);

        let mut proj = PolicyProjector::new(max_budget, DEFAULT_GAMMA_PPM);

        let delta: u64 = kani::any();
        kani::assume(delta > max_budget);

        let res = proj.evaluate(false, delta, 50_000);
        assert!(res.is_err(), "Exceeding max budget must fail");
        assert!(proj.is_halted, "Projector must latch into halted state");
    }

    #[kani::proof]
    fn commutative_step_never_incurs_degradation() {
        let max_budget: u64 = kani::any();
        kani::assume(max_budget > 0 && max_budget <= 1_000_000);

        let mut proj = PolicyProjector::new(max_budget, DEFAULT_GAMMA_PPM);

        let delta: u64 = kani::any();
        let base_margin: u64 = kani::any();
        kani::assume(base_margin <= 1_000_000);

        let res = proj.evaluate(true, delta, base_margin);
        if let Ok(rec) = res {
            assert_eq!(rec.degradation_penalty, 0);
            assert_eq!(rec.effective_margin, base_margin);
            assert_eq!(proj.current_budget_eta, 0);
        }
    }
}
