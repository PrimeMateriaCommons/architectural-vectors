//! # Lie-Algebraic Commutator Signal Aggregator (ADR-0176 PX6)
//!
//! Evaluates emergent multi-agent signals via Lie brackets over the bounded operator space B(H):
//! `[X, Y] = XY - YX`
//! `E_ij(t) = w_i * w_j * [Xi_i, Xi_j]`
//! `E_ensemble = sum(E_ij)`
//! Dynamic agent weights: `w_i = T_i * c_i * r_i`.

#![forbid(unsafe_code)]

/// 2x2 integer matrix representing a bounded state transformation operator in B(H).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LieOperator {
    pub m: [[i64; 2]; 2],
}

impl LieOperator {
    pub const fn zero() -> Self {
        Self { m: [[0, 0], [0, 0]] }
    }

    pub const fn new(m00: i64, m01: i64, m10: i64, m11: i64) -> Self {
        Self {
            m: [[m00, m01], [m10, m11]],
        }
    }

    /// Matrix multiplication: `self * other`.
    pub fn mul(&self, other: &Self) -> Self {
        let a = self.m;
        let b = other.m;
        Self {
            m: [
                [
                    a[0][0].wrapping_mul(b[0][0]).wrapping_add(a[0][1].wrapping_mul(b[1][0])),
                    a[0][0].wrapping_mul(b[0][1]).wrapping_add(a[0][1].wrapping_mul(b[1][1])),
                ],
                [
                    a[1][0].wrapping_mul(b[0][0]).wrapping_add(a[1][1].wrapping_mul(b[1][0])),
                    a[1][0].wrapping_mul(b[0][1]).wrapping_add(a[1][1].wrapping_mul(b[1][1])),
                ],
            ],
        }
    }

    /// Matrix addition: `self + other`.
    pub fn add(&self, other: &Self) -> Self {
        Self {
            m: [
                [
                    self.m[0][0].wrapping_add(other.m[0][0]),
                    self.m[0][1].wrapping_add(other.m[0][1]),
                ],
                [
                    self.m[1][0].wrapping_add(other.m[1][0]),
                    self.m[1][1].wrapping_add(other.m[1][1]),
                ],
            ],
        }
    }

    /// Matrix subtraction: `self - other`.
    pub fn sub(&self, other: &Self) -> Self {
        Self {
            m: [
                [
                    self.m[0][0].wrapping_sub(other.m[0][0]),
                    self.m[0][1].wrapping_sub(other.m[0][1]),
                ],
                [
                    self.m[1][0].wrapping_sub(other.m[1][0]),
                    self.m[1][1].wrapping_sub(other.m[1][1]),
                ],
            ],
        }
    }

    /// Scalar multiplication: `self * scalar`.
    pub fn scale(&self, scalar: i64) -> Self {
        Self {
            m: [
                [self.m[0][0].wrapping_mul(scalar), self.m[0][1].wrapping_mul(scalar)],
                [self.m[1][0].wrapping_mul(scalar), self.m[1][1].wrapping_mul(scalar)],
            ],
        }
    }

    /// Standard Lie bracket / commutator: `[self, other] = self * other - other * self`.
    pub fn bracket(&self, other: &Self) -> Self {
        let xy = self.mul(other);
        let yx = other.mul(self);
        xy.sub(&yx)
    }
}

/// Agent weight parameters determining final authority weight:
/// `w_i = T_i * c_i * r_i`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentWeight {
    /// Inference tier factor (scaled by 1,000).
    pub tier_factor: u64,
    /// Kernel confidence metric (scaled by 1,000).
    pub confidence: u64,
    /// Reputation product (scaled by 1,000).
    pub reputation: u64,
}

impl AgentWeight {
    /// Compute scalar weight (scaled by 1,000).
    pub fn compute_weight(&self) -> u64 {
        let prod = (self.tier_factor as u128)
            .wrapping_mul(self.confidence as u128)
            .wrapping_mul(self.reputation as u128);
        (prod / 1_000_000) as u64
    }
}

/// Multi-agent participant with operator and weight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentParticipant {
    pub agent_id: String,
    pub weight: AgentWeight,
    pub operator: LieOperator,
}

/// Aggregate ensemble signal across multi-agent participants:
/// `E_ij = w_i * w_j * [Xi_i, Xi_j]`
/// `E_ensemble = sum_{i < j} E_ij`.
pub fn compute_ensemble_signal(participants: &[AgentParticipant]) -> LieOperator {
    let mut total = LieOperator::zero();
    let n = participants.len();
    for i in 0..n {
        let w_i = participants[i].weight.compute_weight() as i64;
        for j in (i + 1)..n {
            let w_j = participants[j].weight.compute_weight() as i64;
            let bracket = participants[i].operator.bracket(&participants[j].operator);
            let scalar = (w_i.wrapping_mul(w_j)) / 1_000_000;
            let e_ij = bracket.scale(scalar);
            total = total.add(&e_ij);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commutator_properties() {
        let x = LieOperator::new(1, 2, 3, 4);
        let y = LieOperator::new(5, 6, 7, 8);

        // Annihilation on diagonal: [X, X] = 0
        assert_eq!(x.bracket(&x), LieOperator::zero());

        // Antisymmetry: [X, Y] = -[Y, X]
        let xy = x.bracket(&y);
        let yx = y.bracket(&x);
        assert_eq!(xy.add(&yx), LieOperator::zero());
    }

    #[test]
    fn multi_agent_ensemble_signal_computation() {
        let p1 = AgentParticipant {
            agent_id: "agent_a".to_string(),
            weight: AgentWeight {
                tier_factor: 1000,
                confidence: 1000,
                reputation: 1000,
            },
            operator: LieOperator::new(1, 0, 0, 2),
        };
        let p2 = AgentParticipant {
            agent_id: "agent_b".to_string(),
            weight: AgentWeight {
                tier_factor: 1000,
                confidence: 1000,
                reputation: 1000,
            },
            operator: LieOperator::new(0, 1, 1, 0),
        };

        let ensemble = compute_ensemble_signal(&[p1, p2]);
        // [diag(1, 2), [[0, 1], [1, 0]]]
        // mul1 = [[0, 1], [2, 0]]
        // mul2 = [[0, 2], [1, 0]]
        // diff = [[0, -1], [1, 0]]
        assert_eq!(ensemble.m, [[0, -1], [1, 0]]);
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    fn weight_computation_bounded() {
        let tier: u64 = kani::any();
        let conf: u64 = kani::any();
        let rep: u64 = kani::any();
        kani::assume(tier <= 1_000);
        kani::assume(conf <= 1_000);
        kani::assume(rep <= 1_000);

        let w = AgentWeight {
            tier_factor: tier,
            confidence: conf,
            reputation: rep,
        };
        let computed = w.compute_weight();
        assert!(computed <= 1_000);
    }
}

