//! # Floating-Point Independent Structure Checker (ADR-0176 PX2)
//!
//! Evaluates proposal inputs to generate hardware-independent lawfulness certificates $C$.
//! All operations are conducted over integer exponents and exact prime factorization signatures,
//! eliminating cross-hardware floating-point drift.

#![forbid(unsafe_code)]

use crate::pweh::is_prime;

/// Prime-Encoded Tensor Calculus (PETC) feature representation.
/// Represents a state node as integer exponents over an ordered basis of primes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PetcState {
    /// Basis primes (must be strictly ascending certified primes).
    pub basis: Vec<u64>,
    /// Exponents corresponding to each basis prime.
    pub exponents: Vec<u32>,
}

/// Errors returned by the Structure Checker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureError {
    DimensionMismatch { basis_len: usize, exp_len: usize },
    InvalidPrimeInBasis(u64),
    BasisNotStrictlyAscending,
    ArithmeticOverflow,
}

impl std::fmt::Display for StructureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StructureError::DimensionMismatch { basis_len, exp_len } => {
                write!(
                    f,
                    "PETC dimension mismatch: basis length {basis_len} != exponents length {exp_len}"
                )
            }
            StructureError::InvalidPrimeInBasis(p) => {
                write!(f, "PETC invalid prime in basis: {p}")
            }
            StructureError::BasisNotStrictlyAscending => {
                write!(f, "PETC basis is not strictly ascending")
            }
            StructureError::ArithmeticOverflow => {
                write!(f, "PETC arithmetic overflow in composite evaluation")
            }
        }
    }
}

impl std::error::Error for StructureError {}

impl PetcState {
    /// Construct a verified PETC state vector.
    pub fn new(basis: Vec<u64>, exponents: Vec<u32>) -> Result<Self, StructureError> {
        if basis.len() != exponents.len() {
            return Err(StructureError::DimensionMismatch {
                basis_len: basis.len(),
                exp_len: exponents.len(),
            });
        }
        for (i, &p) in basis.iter().enumerate() {
            if !is_prime(p) {
                return Err(StructureError::InvalidPrimeInBasis(p));
            }
            if i > 0 && basis[i - 1] >= p {
                return Err(StructureError::BasisNotStrictlyAscending);
            }
        }
        Ok(Self { basis, exponents })
    }

    /// Compute composite integer value `p_node = ∏ p_k^{e_k}` with checked overflow.
    pub fn composite_value(&self) -> Result<u64, StructureError> {
        let mut acc = 1u64;
        for (&p, &e) in self.basis.iter().zip(self.exponents.iter()) {
            let mut power = 1u64;
            for _ in 0..e {
                power = power
                    .checked_mul(p)
                    .ok_or(StructureError::ArithmeticOverflow)?;
            }
            acc = acc
                .checked_mul(power)
                .ok_or(StructureError::ArithmeticOverflow)?;
        }
        Ok(acc)
    }

    /// Exact modular divisibility feature evaluation:
    /// `HasFeature(p_node, p_i) ⟺ p_node % p_i == 0`.
    pub fn has_feature(&self, feature_prime: u64) -> bool {
        for (&p, &e) in self.basis.iter().zip(self.exponents.iter()) {
            if p == feature_prime {
                return e > 0;
            }
        }
        false
    }

    /// Evaluate Quadratic Lawfulness Monitor (QLM) condition:
    /// for all primes `p >= 5`, `(p^2 - 1) % 24 == 0`.
    pub fn satisfies_qlm_filter(&self) -> bool {
        for &p in &self.basis {
            if p >= 5 {
                let p2_minus_1 = (p.wrapping_mul(p)).wrapping_sub(1);
                if p2_minus_1 % 24 != 0 {
                    return false;
                }
            }
        }
        true
    }

    /// Generate hardware-independent certificate string $C$.
    pub fn generate_certificate(&self) -> Result<String, StructureError> {
        let val = self.composite_value()?;
        if !self.satisfies_qlm_filter() {
            return Err(StructureError::InvalidPrimeInBasis(0));
        }
        Ok(format!("FP_INDEPENDENT_CERT_0x{val:016X}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn petc_evaluation_and_feature_divisibility() {
        // basis = [2, 3, 5], exponents = [3, 2, 1] -> 2^3 * 3^2 * 5^1 = 8 * 9 * 5 = 360
        let state = PetcState::new(vec![2, 3, 5], vec![3, 2, 1]).unwrap();
        assert_eq!(state.composite_value().unwrap(), 360);
        assert!(state.has_feature(2));
        assert!(state.has_feature(3));
        assert!(state.has_feature(5));
        assert!(!state.has_feature(7));
    }

    #[test]
    fn qlm_filter_holds_for_valid_primes() {
        let state = PetcState::new(vec![2, 3, 5, 7, 11, 13], vec![1, 1, 1, 1, 1, 1]).unwrap();
        assert!(state.satisfies_qlm_filter());
    }

    #[test]
    fn reject_non_prime_or_unordered_basis() {
        // 4 is composite
        assert!(PetcState::new(vec![2, 4], vec![1, 1]).is_err());
        // Unordered basis [5, 3]
        assert!(PetcState::new(vec![5, 3], vec![1, 1]).is_err());
    }
}
