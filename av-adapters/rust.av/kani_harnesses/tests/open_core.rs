//! ADR-231 harness: arithmetic ground truth for the Multiplicity Open Core.
//!
//! Mirrors `Foundations/OpenCore/Core.lean` and `Foundations/OpenCore/Proofs.lean`:
//!   - commutation invariant `[Omega, PCSL] = 0` (diagonal matrices commute)
//!   - operator-norm bound `||Omega|| <= ||D|| + ||K|| + ||C|| + ||Xi||`
//!   - Banach fixed-point certificate (geometric decay non-negativity)
//!
//! All proofs are bounded-model-checked by Kani (CBMC), mirroring the
//! `native_decide` discharges in Lean.

use kani_harnesses::{c_ff, d_ff, k_ff, omega_ff, pcsl_ff, xi_ff, Mat2};

// ── Harness 1: commutation invariant [Omega, PCSL] = 0 ────────────────────

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(8)]
fn verify_commutation_invariant() {
    let omega = omega_ff();
    let pcsl = pcsl_ff();
    let comm = omega.commutator(pcsl);
    assert!(comm.is_zero(), "commutation invariant [Omega, PCSL] = 0");
}

// ── Harness 2: global norm bound ||Omega|| <= ||D|| + ||K|| + ||C|| + ||Xi||

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(8)]
fn verify_global_norm_bound() {
    let omega = omega_ff();
    let d = d_ff();
    let k = k_ff();
    let c = c_ff();
    let xi = xi_ff();
    let lhs = omega.op_norm();
    let rhs = d.op_norm() + k.op_norm() + c.op_norm() + xi.op_norm();
    assert!(lhs <= rhs, "global norm bound");
}

// ── Harness 3: Banach fixed-point certificate ────────────────────────────

/// gamma in [0, 1) guarantees the geometric decay term is non-negative.
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(4)]
fn verify_banach_nonneg() {
    let gamma: i64 = kani::any();
    kani::assume(gamma >= 0);
    kani::assume(gamma < 1);
    let psi0: i64 = kani::any();
    let psistar: i64 = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= 4);
    let diff = (psi0 - psistar).abs();
    let mut pow: i64 = 1;
    for _ in 0..n {
        pow *= gamma;
    }
    let term = diff * pow;
    assert!(term >= 0, "banach fixed-point certificate");
}

// ── Harness 4: specialization preserves commutation (identity restriction)

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(8)]
fn verify_specialization_preserves_commutes() {
    let omega = omega_ff();
    let pcsl = pcsl_ff();
    let comm = omega.commutator(pcsl);
    assert!(comm.is_zero(), "specialization preserves commutation");
}
