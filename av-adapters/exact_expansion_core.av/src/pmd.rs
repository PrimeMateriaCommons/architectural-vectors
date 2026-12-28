//! # Phase Mirror Dissonance (PMD) Diagnostic Engine (ADR-0176 PX6)
//!
//! Implements the 5-step operational loop:
//! 1. **Extract**: Systemic artifact ingestion (claims, goals, constraints, stakeholder roles).
//! 2. **Map Tensions**: Structural contradiction identification across 5 primary systemic axes:
//!    - Autonomy vs Governance
//!    - Probabilistic vs Deterministic Compliance
//!    - Agentic Execution vs Liability
//!    - Velocity vs Data Quality
//!    - Domain Precision vs Platform Scalability
//! 3. **Rank Tensions**: Strategic prioritization via integer arithmetic (`Impact * Tractability / 1000`).
//! 4. **Produce Output**: Materialization of actionable levers (`Owner`, `Action/Lever`, `Metric`, `Horizon`).
//! 5. **Precision Question**: Emits at most one structured clarifying question if blocked by ambiguity.

#![forbid(unsafe_code)]

/// The five primary systemic axes of architectural dissonance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SystemAxis {
    AutonomyVsGovernance,
    ProbabilisticVsDeterministicCompliance,
    AgenticExecutionVsLiability,
    VelocityVsDataQuality,
    DomainPrecisionVsPlatformScalability,
}

impl SystemAxis {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::AutonomyVsGovernance => "Autonomy vs Governance",
            Self::ProbabilisticVsDeterministicCompliance => {
                "Probabilistic vs Deterministic Compliance"
            }
            Self::AgenticExecutionVsLiability => "Agentic Execution vs Liability",
            Self::VelocityVsDataQuality => "Velocity vs Data Quality",
            Self::DomainPrecisionVsPlatformScalability => {
                "Domain Precision vs Platform Scalability"
            }
        }
    }
}

/// Ingested artifacts for PMD Stage 1 (Extract).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArtifactIngestion {
    pub claims: Vec<String>,
    pub goals: Vec<String>,
    pub constraints: Vec<String>,
    pub roles: Vec<String>,
}

/// Extracted systemic context from Stage 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedContext {
    pub claims: Vec<String>,
    pub goals: Vec<String>,
    pub constraints: Vec<String>,
    pub roles: Vec<String>,
}

/// A structural contradiction identified in Stage 2 (Map Tensions).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedTension {
    pub axis: SystemAxis,
    pub stated_intent: String,
    pub operating_incentive: String,
    pub dissonance: String,
    /// Impact factor in per-mille (0..1000).
    pub impact_ppm: u64,
    /// Tractability factor in per-mille (0..1000).
    pub tractability_ppm: u64,
}

impl MappedTension {
    /// Compute strategic priority score in per-mille: `(impact * tractability) / 1000`.
    #[inline]
    pub const fn priority_score(&self) -> u64 {
        calculate_priority_score(self.impact_ppm, self.tractability_ppm)
    }
}

/// Priority score calculator: exact integer per-mille without float.
#[inline]
pub const fn calculate_priority_score(impact_ppm: u64, tractability_ppm: u64) -> u64 {
    let imp = if impact_ppm > 1_000 { 1_000 } else { impact_ppm };
    let trac = if tractability_ppm > 1_000 { 1_000 } else { tractability_ppm };
    (imp * trac) / 1_000
}

/// Actionable governance lever produced in Stage 4 (Produce Output).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionableLever {
    pub owner: String,
    pub action: String,
    pub metric: String,
    pub horizon: String,
}

/// Structured precision question emitted in Stage 5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrecisionQuestion {
    pub target_ambiguity: String,
    pub blocking: bool,
    pub question: String,
}

/// Final PMD Diagnostic Report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticReport {
    pub mirror_summary: String,
    pub tensions: Vec<MappedTension>,
    /// Indices of tensions sorted descending by priority score.
    pub ranked_indices: Vec<usize>,
    pub levers: Vec<ActionableLever>,
    /// At most one structured clarifying question if blocked.
    pub precision_question: Option<PrecisionQuestion>,
}

/// Phase Mirror Dissonance Diagnostic Engine.
pub struct PmdEngine;

impl PmdEngine {
    /// Stage 1: Extract systemic context from ingested artifacts.
    pub fn extract(ingestion: ArtifactIngestion) -> ExtractedContext {
        ExtractedContext {
            claims: ingestion.claims,
            goals: ingestion.goals,
            constraints: ingestion.constraints,
            roles: ingestion.roles,
        }
    }

    /// Stage 2: Map structural tensions across the five systemic axes.
    pub fn map_tensions(ctx: &ExtractedContext) -> Vec<MappedTension> {
        let mut tensions = Vec::new();

        // 1. Autonomy vs Governance
        if !ctx.goals.is_empty() && !ctx.constraints.is_empty() {
            tensions.push(MappedTension {
                axis: SystemAxis::AutonomyVsGovernance,
                stated_intent: "Autonomous multi-agent execution with continuous forward progression".to_string(),
                operating_incentive: "Hard stop interlock on contractivity or margin breach".to_string(),
                dissonance: "System attempts continuous progression while bounded by fail-closed invariants".to_string(),
                impact_ppm: 850,
                tractability_ppm: 900,
            });
        }

        // 2. Probabilistic vs Deterministic Compliance
        if ctx.claims.iter().any(|c| c.contains("AI") || c.contains("probabilistic") || c.contains("heuristic")) {
            tensions.push(MappedTension {
                axis: SystemAxis::ProbabilisticVsDeterministicCompliance,
                stated_intent: "Probabilistic cognitive reasoning output".to_string(),
                operating_incentive: "Zero-tolerance exact rational norm verification at L0".to_string(),
                dissonance: "Probabilistic inference tokens cannot directly satisfy deterministic contraction proofs".to_string(),
                impact_ppm: 950,
                tractability_ppm: 800,
            });
        }

        // 3. Agentic Execution vs Liability
        if ctx.roles.len() > 1 {
            tensions.push(MappedTension {
                axis: SystemAxis::AgenticExecutionVsLiability,
                stated_intent: "Collaborative multi-agent delegation".to_string(),
                operating_incentive: "Immutable per-agent non-repudiation signature via ML-DSA-87".to_string(),
                dissonance: "Decentralized action dispatch requires centralized detached signature anchoring".to_string(),
                impact_ppm: 750,
                tractability_ppm: 850,
            });
        }

        // 4. Velocity vs Data Quality
        tensions.push(MappedTension {
            axis: SystemAxis::VelocityVsDataQuality,
            stated_intent: "Sub-100ns L0 interlock latency".to_string(),
            operating_incentive: "Exhaustive four-field cryptographic hash recurrence".to_string(),
            dissonance: "Throughput demands push toward heuristic bypass while safety demands fixed serialization".to_string(),
            impact_ppm: 900,
            tractability_ppm: 700,
        });

        // 5. Domain Precision vs Platform Scalability
        tensions.push(MappedTension {
            axis: SystemAxis::DomainPrecisionVsPlatformScalability,
            stated_intent: "Domain-specific exact prime monoid factorization".to_string(),
            operating_incentive: "General-purpose agent orchestration platform".to_string(),
            dissonance: "Domain-restricted integer arithmetic limits unstructured string payload throughput".to_string(),
            impact_ppm: 700,
            tractability_ppm: 800,
        });

        tensions
    }

    /// Stage 3: Rank tensions descending by strategic priority score.
    pub fn rank_tensions(tensions: &[MappedTension]) -> Vec<usize> {
        let mut indices: Vec<usize> = (0..tensions.len()).collect();
        indices.sort_by(|&a, &b| {
            let score_a = tensions[a].priority_score();
            let score_b = tensions[b].priority_score();
            score_b.cmp(&score_a)
        });
        indices
    }

    /// Stage 4: Produce actionable levers corresponding to top-ranked tensions.
    pub fn produce_levers(tensions: &[MappedTension], ranking: &[usize]) -> Vec<ActionableLever> {
        ranking
            .iter()
            .take(3)
            .map(|&idx| {
                let t = &tensions[idx];
                match t.axis {
                    SystemAxis::AutonomyVsGovernance => ActionableLever {
                        owner: "Governor".to_string(),
                        action: "Bind fail-closed PolicyProjector with non-commutation budget bounds".to_string(),
                        metric: "Zero unverified state transitions commits".to_string(),
                        horizon: "Immediate".to_string(),
                    },
                    SystemAxis::ProbabilisticVsDeterministicCompliance => ActionableLever {
                        owner: "Kernel Compiler".to_string(),
                        action: "Quarantine float literals and validate PETC prime signatures".to_string(),
                        metric: "100% admissible AST nodes".to_string(),
                        horizon: "Continuous".to_string(),
                    },
                    SystemAxis::AgenticExecutionVsLiability => ActionableLever {
                        owner: "Trust & Defense Plane".to_string(),
                        action: "Anchor Lie-algebraic commutator ensemble with ML-DSA-87 trace signatures".to_string(),
                        metric: "100% detached signature verification rate".to_string(),
                        horizon: "Near-term".to_string(),
                    },
                    SystemAxis::VelocityVsDataQuality => ActionableLever {
                        owner: "Runtime Engine".to_string(),
                        action: "Optimize L0 fast-path gate to execute in <= 100ns p99".to_string(),
                        metric: "L0 latency <= 100ns".to_string(),
                        horizon: "Release".to_string(),
                    },
                    SystemAxis::DomainPrecisionVsPlatformScalability => ActionableLever {
                        owner: "Protocol Architect".to_string(),
                        action: "Enforce four-field canonical PWEH serialization on all state boundaries".to_string(),
                        metric: "Zero serialization deviations".to_string(),
                        horizon: "Architectural".to_string(),
                    },
                }
            })
            .collect()
    }

    /// Stage 5: Precision question resolution (at most one question if blocked by ambiguity).
    pub fn resolve_precision_question(
        ctx: &ExtractedContext,
        tensions: &[MappedTension],
    ) -> Option<PrecisionQuestion> {
        if ctx.claims.is_empty() {
            return Some(PrecisionQuestion {
                target_ambiguity: "Missing claims manifest".to_string(),
                blocking: true,
                question: "What ground-truth architectural claims govern this execution run?".to_string(),
            });
        }
        if tensions.iter().any(|t| t.priority_score() > 750) && ctx.roles.is_empty() {
            return Some(PrecisionQuestion {
                target_ambiguity: "Unassigned governance ownership".to_string(),
                blocking: true,
                question: "Which role is designated to authorize non-commutation budget exhaustion halts?".to_string(),
            });
        }
        None
    }

    /// Execute the full 5-stage PMD diagnostic loop.
    pub fn run_diagnostic(ingestion: ArtifactIngestion) -> DiagnosticReport {
        let claims_count = ingestion.claims.len();
        let ctx = Self::extract(ingestion);
        let tensions = Self::map_tensions(&ctx);
        let ranked_indices = Self::rank_tensions(&tensions);
        let levers = Self::produce_levers(&tensions, &ranked_indices);
        let precision_question = Self::resolve_precision_question(&ctx, &tensions);

        DiagnosticReport {
            mirror_summary: format!(
                "Ingested {} claims, {} goals, {} constraints across {} roles.",
                claims_count,
                ctx.goals.len(),
                ctx.constraints.len(),
                ctx.roles.len()
            ),
            tensions,
            ranked_indices,
            levers,
            precision_question,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pmd_five_stage_loop_nominal() {
        let input = ArtifactIngestion {
            claims: vec!["Probabilistic reasoning substrate".to_string()],
            goals: vec!["Autonomous task completion".to_string()],
            constraints: vec!["Strict contractivity q <= 1 - eps".to_string()],
            roles: vec!["Kernel".to_string(), "Governor".to_string()],
        };

        let report = PmdEngine::run_diagnostic(input);

        // Stage 1 & 2
        assert!(!report.tensions.is_empty());
        assert!(report.tensions.iter().any(|t| t.axis == SystemAxis::AutonomyVsGovernance));

        // Stage 3: Ranking
        assert_eq!(report.ranked_indices.len(), report.tensions.len());
        for w in report.ranked_indices.windows(2) {
            let prev_score = report.tensions[w[0]].priority_score();
            let next_score = report.tensions[w[1]].priority_score();
            assert!(prev_score >= next_score);
        }

        // Stage 4: Levers
        assert!(!report.levers.is_empty());
        assert!(report.levers.len() <= 3);

        // Stage 5: Precision question (non-blocking for well-formed nominal input)
        assert!(report.precision_question.is_none());
    }

    #[test]
    fn pmd_precision_question_triggered_on_empty_claims() {
        let input = ArtifactIngestion {
            claims: vec![],
            goals: vec!["Some goal".to_string()],
            constraints: vec![],
            roles: vec!["Admin".to_string()],
        };

        let report = PmdEngine::run_diagnostic(input);
        assert!(report.precision_question.is_some());
        let q = report.precision_question.unwrap();
        assert!(q.blocking);
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    fn priority_score_bounded() {
        let impact: u64 = kani::any();
        let tractability: u64 = kani::any();
        kani::assume(impact <= 1_000);
        kani::assume(tractability <= 1_000);

        let score = calculate_priority_score(impact, tractability);
        assert!(score <= 1_000);
    }
}
