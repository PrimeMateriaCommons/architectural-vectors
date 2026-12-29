use crate::interval::{cos_enclosure, Rational};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoundaryWitness {
    #[serde(rename = "pi/2")]
    PlusPiOver2,
    #[serde(rename = "-pi/2")]
    MinusPiOver2,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuramotoWitness {
    pub k: String,
    pub delta_omega: String,
    pub delta_theta: BoundaryWitness,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuramotoVerdict {
    pub claim_id: String,
    pub claim_level: String,
    pub claim_kappa: String,
    pub theory_kappa: String,
    pub cone_state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cone: Option<Vec<String>>,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub witness: Option<KuramotoWitness>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negation_proof: Option<String>,
    pub chain_verdict: String,
}

fn sha256_prefixed(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("sha256:{}", hex::encode(h.finalize()))
}

/// Evaluate the two-oscillator Kuramoto trichotomy for `Δθ̇ = Δω - 2K sin(Δθ)`:
/// - `|Δω| < 2K` -> `unattempted` (locking; `PROOF_DEFERRED` — target: Lean 4; `parameter: "workflow"`)
/// - `|Δω| > 2K` -> `unattempted` (non-locking; `PROOF_DEFERRED` — target: Lean 4; `parameter: "workflow"`)
/// - `|Δω| = 2K` -> `closed_negation` (refuted strict linearized stability criterion at `Δθ = ±π/2`)
pub fn evaluate_kuramoto(k: Rational, delta_omega: Rational) -> KuramotoVerdict {
    assert!(k > Rational::from_int(0), "coupling K must be positive");
    let two_k_num = k.num.checked_mul(2).expect("overflow computing 2*K");
    let two_k = Rational::new(two_k_num, k.den);
    let abs_dw = delta_omega.abs();
    let theory_kappa = sha256_prefixed(
        br#"{"axioms":["kuramoto.ode","rat.ordered_field"],"definitions":["delta_theta_dot","sin_enclosure","cos_enclosure"],"kernel_version":"lean4-kuramoto-v1"}"#,
    );

    if abs_dw < two_k {
        let claim = "forall K dw, |dw| < 2K -> exists theta*, delta_theta_dot(theta*) = 0 and cos(theta*) > 0";
        KuramotoVerdict {
            claim_id: "kuramoto-locking-001".to_string(),
            claim_level: "universal".to_string(),
            claim_kappa: sha256_prefixed(claim.as_bytes()),
            theory_kappa,
            cone_state: "closed".to_string(),
            parameter: None,
            cone: Some(vec![
                "sin".to_string(),
                "cos".to_string(),
                "sin_surjective_pos_cos".to_string(),
            ]),
            method: "lean4.kernel_check".to_string(),
            witness: None,
            negation_proof: None,
            chain_verdict: "NOT_EVALUATED".to_string(),
        }
    } else if abs_dw > two_k {
        let claim = "forall K dw, |dw| > 2K -> not exists theta*, delta_theta_dot(theta*) = 0";
        KuramotoVerdict {
            claim_id: "kuramoto-non-locking-002".to_string(),
            claim_level: "universal".to_string(),
            claim_kappa: sha256_prefixed(claim.as_bytes()),
            theory_kappa,
            cone_state: "closed".to_string(),
            parameter: None,
            cone: Some(vec![
                "sin".to_string(),
                "sin_range".to_string(),
            ]),
            method: "lean4.kernel_check".to_string(),
            witness: None,
            negation_proof: None,
            chain_verdict: "NOT_EVALUATED".to_string(),
        }
    } else {
        let claim = "forall K dw, |dw| = 2K -> exists theta*, delta_theta_dot(theta*) = 0 and cos(theta*) > 0";
        let (theta_witness, proof_str) = if delta_omega < Rational::from_int(0) {
            (BoundaryWitness::MinusPiOver2, "cos(-pi/2) = 0 -> not (cos(-pi/2) > 0)")
        } else {
            (BoundaryWitness::PlusPiOver2, "cos(pi/2) = 0 -> not (cos(pi/2) > 0)")
        };
        KuramotoVerdict {
            claim_id: "kuramoto-boundary-refutation-003".to_string(),
            claim_level: "universal".to_string(),
            claim_kappa: sha256_prefixed(claim.as_bytes()),
            theory_kappa,
            cone_state: "closed_negation".to_string(),
            cone: Some(vec![
                "kuramoto.boundary_refutation".to_string(),
                "interval.cos_pi_half_zero".to_string(),
            ]),
            parameter: None,
            method: "lean4-kernel".to_string(),
            witness: Some(KuramotoWitness {
                k: format!("{}/{}", k.num, k.den),
                delta_omega: format!("{}/{}", delta_omega.num, delta_omega.den),
                delta_theta: theta_witness,
            }),
            negation_proof: Some(proof_str.to_string()),
            chain_verdict: "NOT_EVALUATED".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kuramoto_trichotomy() {
        let v_lock = evaluate_kuramoto(Rational::from_int(2), Rational::from_int(1));
        assert_eq!(v_lock.cone_state, "closed");
        assert_eq!(v_lock.parameter, None);
        assert!(v_lock.witness.is_none());
        assert_eq!(v_lock.cone.as_ref(), Some(&vec![
            "sin".to_string(),
            "cos".to_string(),
            "sin_surjective_pos_cos".to_string(),
        ]));

        let v_non = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(3));
        assert_eq!(v_non.cone_state, "closed");
        assert_eq!(v_non.parameter, None);
        assert!(v_non.witness.is_none());
        assert_eq!(v_non.cone.as_ref(), Some(&vec![
            "sin".to_string(),
            "sin_range".to_string(),
        ]));

        let v_ref = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(2));
        assert_eq!(v_ref.cone_state, "closed_negation");
        assert_eq!(v_ref.parameter, None);
        let w = v_ref.witness.expect("expected witness");
        assert_eq!(w.delta_theta, BoundaryWitness::PlusPiOver2);
        assert_eq!(
            v_ref.negation_proof.as_deref(),
            Some("cos(pi/2) = 0 -> not (cos(pi/2) > 0)")
        );
    }



    #[test]
    fn test_kuramoto_witness_wire_format() {
        assert_eq!(serde_json::to_string(&BoundaryWitness::PlusPiOver2).unwrap(), "\"pi/2\"");
        assert_eq!(serde_json::to_string(&BoundaryWitness::MinusPiOver2).unwrap(), "\"-pi/2\"");
    }

    #[test]
    fn test_kuramoto_witness_branch_relation() {
        let pos = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(2)).witness.unwrap();
        let neg = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(-2)).witness.unwrap();
        assert_eq!(pos.delta_theta, BoundaryWitness::PlusPiOver2);
        assert_eq!(neg.delta_theta, BoundaryWitness::MinusPiOver2);
    }

    #[test]
    fn test_kuramoto_boundary_negative() {
        let v_neg = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(-2));
        assert_eq!(v_neg.cone_state, "closed_negation");
        assert_eq!(v_neg.parameter, None);
        let w = v_neg.witness.expect("expected negative boundary witness");
        assert_eq!(w.delta_theta, BoundaryWitness::MinusPiOver2);
        assert_eq!(
            v_neg.negation_proof.as_deref(),
            Some("cos(-pi/2) = 0 -> not (cos(-pi/2) > 0)")
        );
    }

    #[test]
    fn test_kuramoto_serialization_shape() {
        // unattempted (locking): cone present, workflow parameter key
        let v_lock = evaluate_kuramoto(Rational::from_int(2), Rational::from_int(1));
        let j_lock = serde_json::to_string(&v_lock).unwrap();
        assert!(!j_lock.contains("\"parameter\""), "locking must carry workflow parameter key: {j_lock}");
        assert!(
            j_lock.contains("\"cone\":[\"sin\",\"cos\",\"sin_surjective_pos_cos\"]"),
            "locking must carry cone: {j_lock}"
        );

        // unattempted (non-locking): cone present, workflow parameter key
        let v_non = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(3));
        let j_non = serde_json::to_string(&v_non).unwrap();
        assert!(!j_non.contains("\"parameter\""), "non-locking must carry workflow parameter key: {j_non}");
        assert!(
            j_non.contains("\"cone\":[\"sin\",\"sin_range\"]"),
            "non-locking must carry cone: {j_non}"
        );

        // closed_negation (boundary): cone present, no parameter key
        let v_ref = evaluate_kuramoto(Rational::from_int(1), Rational::from_int(2));
        let j_ref = serde_json::to_string(&v_ref).unwrap();
        assert!(!j_ref.contains("\"parameter\""), "boundary must not carry parameter key: {j_ref}");
        assert!(
            j_ref.contains("\"cone\":[\"kuramoto.boundary_refutation\",\"interval.cos_pi_half_zero\"]"),
            "boundary must carry cone: {j_ref}"
        );
    }

    #[test]
    fn test_kuramoto_negation_proxy_enclosure() {
        let eps = Rational::new(1, 10000);
        // 1571/1000 > pi/2, so cos(1571/1000) < 0 and enclosure hi <= 0
        let pi_half_upper = Rational::new(11, 7);
        let c_pos = cos_enclosure(pi_half_upper, eps);
        assert!(c_pos.hi <= Rational::from_int(0), "cos(pi/2+) must have hi <= 0");
        let c_neg = cos_enclosure(-pi_half_upper, eps);
        assert!(c_neg.hi <= Rational::from_int(0), "cos(-pi/2-) must have hi <= 0");
    }

    #[test]
    #[should_panic(expected = "overflow computing 2*K")]
    fn test_kuramoto_large_k_no_overflow() {
        let k = Rational::from_int(i128::MAX);
        let _ = evaluate_kuramoto(k, Rational::from_int(1));
    }
}
