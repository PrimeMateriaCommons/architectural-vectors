//! # Prime-Weighted Execution Hashing (PWEH) Core Engine (ADR-0176 PX1)
//!
//! Provides:
//! 1. Zero-dependency standard SHA-256 (FIPS 180-4) implementation.
//! 2. Lossless four-field `bind_step` operator:
//!    `S_integrity(t) = Hash_PQC(S_integrity(t-1) ‖ p^t ‖ ‖A_{p^t} T(t)‖_mult ‖ M(t))`
//! 3. Deterministic primality certification for prime weights.
//! 4. Path-dependent tamper resistance across execution traces.
//! 5. Strict sequence index monotonicity enforcement and non-monotonic abort.
//! 6. Kani bounded model checking proofs for injectivity.

#![forbid(unsafe_code)]

/// Width of every PWEH field (`[u8; 32]`).
pub const BLOCK_LEN: usize = 32;

/// Width of the four-field binding (`4 * 32 = 128` bytes).
pub const BIND_LEN: usize = 4 * BLOCK_LEN;

/// SHA-256 initial hash values (FIPS 180-4 §5.3.3).
const SHA256_H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
    0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// SHA-256 round constants (FIPS 180-4 §4.2.2).
const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5,
    0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
    0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
    0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

#[inline(always)]
fn ch(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (!x & z)
}

#[inline(always)]
fn maj(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
}

#[inline(always)]
fn sigma0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}

#[inline(always)]
fn sigma1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}

#[inline(always)]
fn gamma0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

#[inline(always)]
fn gamma1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

/// Compute canonical SHA-256 digest of arbitrary byte slices (zero-dependency FIPS 180-4).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut state = SHA256_H0;
    let bit_len = (data.len() as u64).wrapping_mul(8);

    let mut buffer = Vec::with_capacity(data.len() + 72);
    buffer.extend_from_slice(data);
    buffer.push(0x80);
    while (buffer.len() % 64) != 56 {
        buffer.push(0x00);
    }
    buffer.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in buffer.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            let offset = i * 4;
            w[i] = u32::from_be_bytes([
                chunk[offset],
                chunk[offset + 1],
                chunk[offset + 2],
                chunk[offset + 3],
            ]);
        }
        for i in 16..64 {
            w[i] = gamma1(w[i - 2])
                .wrapping_add(w[i - 7])
                .wrapping_add(gamma0(w[i - 15]))
                .wrapping_add(w[i - 16]);
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];

        for i in 0..64 {
            let t1 = h
                .wrapping_add(sigma1(e))
                .wrapping_add(ch(e, f, g))
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let t2 = sigma0(a).wrapping_add(maj(a, b, c));

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    let mut output = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        output[i * 4..(i + 1) * 4].copy_from_slice(&word.to_be_bytes());
    }
    output
}

/// 256-bit big-endian encoding of a 64-bit unsigned integer.
#[inline]
pub fn be256(v: u64) -> [u8; BLOCK_LEN] {
    let mut block = [0u8; BLOCK_LEN];
    block[BLOCK_LEN - 8..].copy_from_slice(&v.to_be_bytes());
    block
}

/// Governance metadata `M(t)` digest. Folds arbitrary payloads into a fixed 32-byte field.
#[inline]
pub fn hash_meta(meta: &[u8]) -> [u8; BLOCK_LEN] {
    sha256(meta)
}

/// Lossless four-field binding for one PWEH step in exact ADR order:
/// `prev(32) ‖ prime(32) ‖ norm(32) ‖ meta(32)`.
#[inline]
pub fn bind_step(
    prev: [u8; BLOCK_LEN],
    prime: [u8; BLOCK_LEN],
    norm: [u8; BLOCK_LEN],
    meta: [u8; BLOCK_LEN],
) -> [u8; BIND_LEN] {
    let mut block = [0u8; BIND_LEN];
    block[..BLOCK_LEN].copy_from_slice(&prev);
    block[BLOCK_LEN..2 * BLOCK_LEN].copy_from_slice(&prime);
    block[2 * BLOCK_LEN..3 * BLOCK_LEN].copy_from_slice(&norm);
    block[3 * BLOCK_LEN..].copy_from_slice(&meta);
    block
}

/// Hash the 128-byte four-field block via SHA-256 (instantiating `Hash_PQC`).
#[inline]
pub fn hash_bind(block: &[u8; BIND_LEN]) -> [u8; BLOCK_LEN] {
    sha256(block)
}

/// Deterministic primality check for 64-bit unsigned integers.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut i = 5u64;
    while i.saturating_mul(i) <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i = match i.checked_add(6) {
            Some(next) => next,
            None => break,
        };
    }
    true
}

/// Errors returned by the PWEH integrity chaining module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PwehError {
    /// Non-monotonic sequence index abort: sequence index must strictly increment.
    NonMonotonicSequenceIndex { expected: u64, actual: u64 },
    /// The specified prime weight failed primality validation.
    InvalidPrimeWeight(u64),
    /// Hash discontinuity: previous hash does not match chain head.
    HashDiscontinuity { expected: [u8; 32], actual: [u8; 32] },
    /// Tamper detected: computed record hash differs from declared hash.
    TamperDetected { expected: [u8; 32], actual: [u8; 32] },
}

impl std::fmt::Display for PwehError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PwehError::NonMonotonicSequenceIndex { expected, actual } => {
                write!(
                    f,
                    "PWEH abort: non-monotonic sequence index (expected {expected}, got {actual})"
                )
            }
            PwehError::InvalidPrimeWeight(p) => {
                write!(f, "PWEH abort: invalid prime weight {p}")
            }
            PwehError::HashDiscontinuity { .. } => {
                write!(f, "PWEH abort: hash discontinuity")
            }
            PwehError::TamperDetected { .. } => {
                write!(f, "PWEH abort: tamper detected")
            }
        }
    }
}

impl std::error::Error for PwehError {}

/// Rolling PWEH integrity state `S_integrity(t)` with sequence tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PwevhIntegrity {
    state: [u8; BLOCK_LEN],
    sequence_index: u64,
}

impl PwevhIntegrity {
    /// Initialize with an initial seed and sequence index 0.
    pub const fn new(seed: [u8; BLOCK_LEN]) -> Self {
        Self {
            state: seed,
            sequence_index: 0,
        }
    }

    /// Retrieve the current attested state digest.
    pub const fn attested(&self) -> [u8; BLOCK_LEN] {
        self.state
    }

    /// Current sequence index.
    pub const fn sequence_index(&self) -> u64 {
        self.sequence_index
    }

    /// Apply one prime-weighted execution step with strict sequence index monotonicity.
    pub fn step(
        &mut self,
        next_seq: u64,
        prime: [u8; BLOCK_LEN],
        norm: [u8; BLOCK_LEN],
        meta: [u8; BLOCK_LEN],
    ) -> Result<[u8; BLOCK_LEN], PwehError> {
        let expected = self.sequence_index + 1;
        if next_seq != expected {
            return Err(PwehError::NonMonotonicSequenceIndex {
                expected,
                actual: next_seq,
            });
        }
        let bound = bind_step(self.state, prime, norm, meta);
        self.state = hash_bind(&bound);
        self.sequence_index = next_seq;
        Ok(self.state)
    }

    /// Convenience step with `u64`-sized fields for prime index, integer norm, and metadata digest.
    pub fn step_u64(
        &mut self,
        next_seq: u64,
        prime: u64,
        norm: u64,
        meta: [u8; BLOCK_LEN],
    ) -> Result<[u8; BLOCK_LEN], PwehError> {
        if !is_prime(prime) {
            return Err(PwehError::InvalidPrimeWeight(prime));
        }
        self.step(next_seq, be256(prime), be256(norm), meta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed() -> [u8; BLOCK_LEN] {
        [0xab; BLOCK_LEN]
    }

    #[test]
    fn chain_is_deterministic_adr_0176() {
        let meta_a = hash_meta(b"epoch-1 governance");
        let meta_b = hash_meta(b"epoch-2 governance");

        let mut left = PwevhIntegrity::new(seed());
        assert!(left.step_u64(1, 2, 9, meta_a).is_ok());
        assert!(left.step_u64(2, 3, 27, meta_b).is_ok());

        let mut right = PwevhIntegrity::new(seed());
        assert!(right.step_u64(1, 2, 9, meta_a).is_ok());
        assert!(right.step_u64(2, 3, 27, meta_b).is_ok());

        assert_eq!(left.attested(), right.attested());
        assert_eq!(left.sequence_index(), 2);
    }

    #[test]
    fn path_dependence_reorder_adr_0176() {
        let meta_a = hash_meta(b"epoch-1 governance");
        let meta_b = hash_meta(b"epoch-2 governance");

        let mut ab = PwevhIntegrity::new(seed());
        assert!(ab.step_u64(1, 2, 9, meta_a).is_ok());
        assert!(ab.step_u64(2, 3, 27, meta_b).is_ok());

        let mut ba = PwevhIntegrity::new(seed());
        assert!(ba.step_u64(1, 3, 27, meta_b).is_ok());
        assert!(ba.step_u64(2, 2, 9, meta_a).is_ok());

        assert_ne!(ab.attested(), ba.attested());
    }

    #[test]
    fn non_monotonic_sequence_index_aborts() {
        let meta = hash_meta(b"rules of engagement");
        let mut chain = PwevhIntegrity::new(seed());
        assert!(chain.step_u64(1, 2, 9, meta).is_ok());

        // Skipping sequence index 2 to 3 must abort fail-closed
        let err = chain.step_u64(3, 3, 15, meta).unwrap_err();
        assert_eq!(
            err,
            PwehError::NonMonotonicSequenceIndex {
                expected: 2,
                actual: 3
            }
        );
    }

    #[test]
    fn non_prime_channel_fails_closed() {
        let meta = hash_meta(b"rules of engagement");
        let mut chain = PwevhIntegrity::new(seed());
        // 4 is composite; must reject
        let err = chain.step_u64(1, 4, 9, meta).unwrap_err();
        assert_eq!(err, PwehError::InvalidPrimeWeight(4));
    }

    #[test]
    fn bind_is_lossless_and_ordered_adr_0176() {
        let prev = [1u8; BLOCK_LEN];
        let prime = [2u8; BLOCK_LEN];
        let norm = [3u8; BLOCK_LEN];
        let meta = [4u8; BLOCK_LEN];
        let block = bind_step(prev, prime, norm, meta);

        assert_eq!(block.len(), 128);
        assert_eq!(&block[0..32], &prev);
        assert_eq!(&block[32..64], &prime);
        assert_eq!(&block[64..96], &norm);
        assert_eq!(&block[96..128], &meta);
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    #[kani::proof]
    pub fn be256_is_injective() {
        let a: u64 = kani::any();
        let b: u64 = kani::any();
        kani::assume(be256(a) == be256(b));
        assert_eq!(a, b);
    }

    #[kani::proof]
    pub fn two_field_bind_injective() {
        let a: u64 = kani::any();
        let b: u64 = kani::any();
        let c: u64 = kani::any();
        let d: u64 = kani::any();

        let mut left = [0u8; 2 * BLOCK_LEN];
        left[..BLOCK_LEN].copy_from_slice(&be256(a));
        left[BLOCK_LEN..].copy_from_slice(&be256(b));

        let mut right = [0u8; 2 * BLOCK_LEN];
        right[..BLOCK_LEN].copy_from_slice(&be256(c));
        right[BLOCK_LEN..].copy_from_slice(&be256(d));

        kani::assume(left == right);
        assert_eq!(a, c);
        assert_eq!(b, d);
    }
}
