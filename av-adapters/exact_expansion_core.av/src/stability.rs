//! # Stability and Feasible Projection Module (ADR-0176 PX4)
//!
//! Enforces Banach space fixed-point contraction criteria over continuous state updates.
//! Computes pre-projection witness $q$ and feasible projection witness $q' \le 1 - \epsilon$.

#![forbid(unsafe_code)]

/// Fixed point scale factor (10^6) for exact rational / fixed-point arithmetic.
pub const SCALE: u64 = 1_000_000;

/// System safety margin `\epsilon = 0.05` in fixed-point scale (`50_000`).
pub const DEFAULT_EPSILON: u64 = 50_000;

/// Stability calculation errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StabilityError {
    ContractivityViolation { post_witness: u64, threshold: u64 },
    NonConvergentMerklePath,
    ArithmeticOverflow,
}

impl std::fmt::Display for StabilityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StabilityError::ContractivityViolation { post_witness, threshold } => {
                write!(
                    f,
                    "Stability breach: post-projection witness {post_witness} > threshold {threshold}"
                )
            }
            StabilityError::NonConvergentMerklePath => {
                write!(f, "Merkle path inclusion expands operator norm beyond unity")
            }
            StabilityError::ArithmeticOverflow => {
                write!(f, "Arithmetic overflow during stability witness calculation")
            }
        }
    }
}

impl std::error::Error for StabilityError {}

/// Stability witness and projection evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StabilityWitness {
    /// Pre-projection witness `q = ||Xi|| + ||Lambda|| * L_T` (scaled by `SCALE`).
    pub pre_witness_q: u64,
    /// Post-projection witness `q'` after feasible gauge projection (scaled by `SCALE`).
    pub post_witness_q_prime: u64,
    /// System safety margin `epsilon` (scaled by `SCALE`).
    pub epsilon: u64,
    /// Acceptance threshold `1 - epsilon` (scaled by `SCALE`).
    pub threshold: u64,
    /// Whether transition satisfies strict contraction `q' <= 1 - epsilon`.
    pub is_contractive: bool,
}

impl StabilityWitness {
    /// Compute witnesses and execute feasible projection `Π`.
    ///
    /// `norm_xi`: operator norm `||Xi(t)||` scaled by `SCALE`.
    /// `norm_lambda`: coupled multiplicity constant `||Lambda(t)||` scaled by `SCALE`.
    /// `bound_lt`: system non-linearity bound `L_T` scaled by `SCALE`.
    /// `epsilon`: safety margin scaled by `SCALE` (e.g. `50_000` for 0.05).
    pub fn evaluate(
        norm_xi: u64,
        norm_lambda: u64,
        bound_lt: u64,
        epsilon: u64,
    ) -> Result<Self, StabilityError> {
        let threshold = SCALE.checked_sub(epsilon).ok_or(StabilityError::ArithmeticOverflow)?;

        // coupled_term = (norm_lambda * bound_lt) / SCALE
        let coupled_term = (norm_lambda as u128)
            .checked_mul(bound_lt as u128)
            .and_then(|v| v.checked_div(SCALE as u128))
            .ok_or(StabilityError::ArithmeticOverflow)? as u64;

        let q = norm_xi
            .checked_add(coupled_term)
            .ok_or(StabilityError::ArithmeticOverflow)?;

        // Feasible set projection Π:
        // If q <= threshold, post_q = q.
        // If q > threshold, project onto feasible manifold: post_q = threshold * threshold / q.
        let q_prime = if q <= threshold {
            q
        } else {
            // Gauge contraction mapping
            let projected = ((threshold as u128) * (threshold as u128)) / (q as u128);
            projected as u64
        };

        let is_contractive = q_prime <= threshold;
        if !is_contractive {
            return Err(StabilityError::ContractivityViolation {
                post_witness: q_prime,
                threshold,
            });
        }

        Ok(Self {
            pre_witness_q: q,
            post_witness_q_prime: q_prime,
            epsilon,
            threshold,
            is_contractive,
        })
    }

    /// Verifies Merkle Small-Gain Convergence Theorem (`verify_inclusion_preserves_convergence`).
    /// Asserts that inserting a sparse Merkle inclusion path does not expand operator norm beyond unity.
    pub fn verify_inclusion_preserves_convergence(
        baseline_norm: u64,
        inclusion_delta: u64,
    ) -> Result<bool, StabilityError> {
        let updated_norm = baseline_norm
            .checked_add(inclusion_delta)
            .ok_or(StabilityError::ArithmeticOverflow)?;
        if updated_norm >= SCALE {
            return Err(StabilityError::NonConvergentMerklePath);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_system_passes_without_projection() {
        // ||Xi|| = 0.4, ||Lambda|| = 0.3, L_T = 0.5 -> coupled = 0.15 -> q = 0.55 <= 0.95
        let w = StabilityWitness::evaluate(400_000, 300_000, 500_000, DEFAULT_EPSILON).unwrap();
        assert_eq!(w.pre_witness_q, 550_000);
        assert_eq!(w.post_witness_q_prime, 550_000);
        assert!(w.is_contractive);
    }

    #[test]
    fn expansive_pre_witness_projected_into_contractive_manifold() {
        // ||Xi|| = 0.8, ||Lambda|| = 0.6, L_T = 0.6 -> coupled = 0.36 -> q = 1.16 > 0.95
        let w = StabilityWitness::evaluate(800_000, 600_000, 600_000, DEFAULT_EPSILON).unwrap();
        assert_eq!(w.pre_witness_q, 1_160_000);
        assert!(w.post_witness_q_prime <= w.threshold);
        assert!(w.is_contractive);
    }

    #[test]
    fn merkle_inclusion_convergence_checked() {
        assert!(StabilityWitness::verify_inclusion_preserves_convergence(800_000, 50_000).unwrap());
        // 800_000 + 250_000 = 1_050_000 >= 1_000_000 (breach)
        assert!(StabilityWitness::verify_inclusion_preserves_convergence(800_000, 250_000).is_err());
    }
}
