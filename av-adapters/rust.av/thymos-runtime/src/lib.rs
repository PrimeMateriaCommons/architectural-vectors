//! Thymos Runtime Specification (ADR-AHGI-003).
//!
//! Implements the discrete `MultiplicityCell` operator, per-session phase
//! classification with cross-session coherence, deterministic ACE budget
//! debiting, and Lyapunov contraction certification.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskTier {
    Tier1Informational,
    Tier2Advisory,
    Tier3ClinicalDecision,
    Tier4AutonomousAction,
}

impl RiskTier {
    /// Finite state vector dimension per risk tier.
    pub fn state_dim(self) -> usize {
        match self {
            RiskTier::Tier1Informational => 256,
            RiskTier::Tier2Advisory => 512,
            RiskTier::Tier3ClinicalDecision | RiskTier::Tier4AutonomousAction => 1024,
        }
    }

    /// Maximum permissible contraction bound λ.
    pub fn max_lambda(self) -> f64 {
        match self {
            RiskTier::Tier1Informational | RiskTier::Tier2Advisory => 0.99,
            RiskTier::Tier3ClinicalDecision | RiskTier::Tier4AutonomousAction => 0.95,
        }
    }

    /// Integer ACE budget multiplier per transition.
    pub fn ace_cost(self) -> u64 {
        match self {
            RiskTier::Tier1Informational | RiskTier::Tier2Advisory => 1,
            RiskTier::Tier3ClinicalDecision => 2,
            RiskTier::Tier4AutonomousAction => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseLabel {
    Contractive,
    NearCritical,
    Chaotic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionError {
    DimensionMismatch { expected: usize, actual: usize },
    AceBudgetExhausted,
    ReadOnlyDegraded,
    TensorCollapse,
    CslProjectionCollapse,
    EmpiricalGateCollapse,
    LyapunovCollapseDrift,
}

/// Deterministic ACE budget tracker (debited at transition start).
#[derive(Debug, Clone)]
pub struct AceBudget {
    remaining: u64,
    read_only: bool,
}

impl AceBudget {
    pub fn new(initial_units: u64) -> Self {
        Self {
            remaining: initial_units,
            read_only: initial_units == 0,
        }
    }

    pub fn remaining(&self) -> u64 {
        self.remaining
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Debit at transition start; transitions to Read-Only Degradation State at 0.
    pub fn debit(&mut self, cost: u64) -> Result<(), TransitionError> {
        if self.read_only {
            return Err(TransitionError::ReadOnlyDegraded);
        }
        if self.remaining < cost {
            self.remaining = 0;
            self.read_only = true;
            return Err(TransitionError::AceBudgetExhausted);
        }
        self.remaining -= cost;
        if self.remaining == 0 {
            self.read_only = true;
        }
        Ok(())
    }
}

/// Discrete MultiplicityCell executing T_Λm -> Π_CSL -> P_E.
#[derive(Debug, Clone)]
pub struct MultiplicityCell {
    pub tier: RiskTier,
    pub budget: AceBudget,
    pub r_min_floor: f64,
    pub last_lyapunov: Option<f64>,
    pub consecutive_breaches: u32,
}

impl MultiplicityCell {
    pub fn new(tier: RiskTier, initial_ace: u64) -> Self {
        Self {
            tier,
            budget: AceBudget::new(initial_ace),
            r_min_floor: 0.0,
            last_lyapunov: None,
            consecutive_breaches: 0,
        }
    }

    /// Execute ψ_{t+1} = P_E · Π_CSL · T_Λm(ψ_t, x_t).
    pub fn step<F1, F2, F3>(
        &mut self,
        psi: &[f64],
        t_lambda: F1,
        pi_csl: F2,
        p_e: F3,
    ) -> Result<(Vec<f64>, PhaseLabel), TransitionError>
    where
        F1: FnOnce(&[f64]) -> Option<Vec<f64>>,
        F2: FnOnce(&[f64]) -> Option<Vec<f64>>,
        F3: FnOnce(&[f64], f64) -> Option<Vec<f64>>,
    {
        if psi.len() != self.tier.state_dim() {
            return Err(TransitionError::DimensionMismatch {
                expected: self.tier.state_dim(),
                actual: psi.len(),
            });
        }

        // Debit ACE budget at transition start.
        self.budget.debit(self.tier.ace_cost())?;

        // 1. T_Λm (Tensor Evolution)
        let after_t = t_lambda(psi).ok_or(TransitionError::TensorCollapse)?;
        // 2. Π_CSL (Ethical / Sovereign Constraint Projection)
        let after_csl = pi_csl(&after_t).ok_or(TransitionError::CslProjectionCollapse)?;
        // 3. P_E (Empirical Projection / Coherence Gate)
        let next = p_e(&after_csl, self.r_min_floor).ok_or(TransitionError::EmpiricalGateCollapse)?;

        let norm_in = l2_norm(psi);
        let norm_out = l2_norm(&next);

        // Lyapunov check
        if let Some(prev_v) = self.last_lyapunov {
            if norm_out > prev_v {
                self.consecutive_breaches += 1;
                if self.consecutive_breaches >= 2 {
                    return Err(TransitionError::LyapunovCollapseDrift);
                }
            } else {
                self.consecutive_breaches = 0;
            }
        }
        self.last_lyapunov = Some(norm_out);

        let ratio = if norm_in > 0.0 { norm_out / norm_in } else { 0.0 };
        let label = if ratio <= self.tier.max_lambda() {
            PhaseLabel::Contractive
        } else if ratio <= 1.0 {
            PhaseLabel::NearCritical
        } else {
            PhaseLabel::Chaotic
        };

        Ok((next, label))
    }
}

/// Cross-session coherence aggregator (`spectral_integrity_agent`).
pub fn aggregate_coherence(labels: &[PhaseLabel], current_r_min: f64) -> f64 {
    if labels.is_empty() {
        return current_r_min;
    }
    let chaotic = labels.iter().filter(|&&l| l == PhaseLabel::Chaotic).count();
    if chaotic > 0 {
        (current_r_min + 0.05 * (chaotic as f64 / labels.len() as f64)).min(1.0)
    } else {
        current_r_min
    }
}

fn l2_norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_dimension_and_projection_order() {
        let mut cell = MultiplicityCell::new(RiskTier::Tier1Informational, 2);
        let bad = vec![1.0; 10];
        assert_eq!(
            cell.step(&bad, |v| Some(v.to_vec()), |v| Some(v.to_vec()), |v, _| Some(v.to_vec())),
            Err(TransitionError::DimensionMismatch { expected: 256, actual: 10 })
        );

        let psi = vec![1.0; 256];
        let res = cell.step(
            &psi,
            |v| Some(v.iter().map(|x| x * 0.9).collect()),
            |v| Some(v.to_vec()),
            |v, _| Some(v.to_vec()),
        );
        assert!(matches!(res, Ok((_, PhaseLabel::Contractive))));
        assert_eq!(cell.budget.remaining(), 1);
    }

    #[test]
    fn debits_on_failure_and_degrades_at_zero() {
        let mut cell = MultiplicityCell::new(RiskTier::Tier3ClinicalDecision, 2);
        let psi = vec![1.0; 1024];
        let err = cell.step(&psi, |_| None, |v| Some(v.to_vec()), |v, _| Some(v.to_vec()));
        assert_eq!(err, Err(TransitionError::TensorCollapse));
        assert_eq!(cell.budget.remaining(), 0);
        assert!(cell.budget.is_read_only());
    }

    #[test]
    fn detects_lyapunov_collapse_on_consecutive_breaches() {
        let mut cell = MultiplicityCell::new(RiskTier::Tier2Advisory, 10);
        let psi = vec![1.0; 512];
        let _ = cell.step(&psi, |v| Some(v.to_vec()), |v| Some(v.to_vec()), |v, _| Some(v.to_vec()));
        let _ = cell.step(&psi, |v| Some(v.iter().map(|x| x * 1.1).collect()), |v| Some(v.to_vec()), |v, _| Some(v.to_vec()));
        let err = cell.step(&psi, |v| Some(v.iter().map(|x| x * 1.2).collect()), |v| Some(v.to_vec()), |v, _| Some(v.to_vec()));
        assert_eq!(err, Err(TransitionError::LyapunovCollapseDrift));
    }
}
