//! ADR-231 harness: Euler's theorem congruence for a bounded range.
//!
//! Verifies `a^φ(n) ≡ 1 (mod n)` for every `n ∈ [2, 64]` and every
//! `a` coprime to `n`, where `φ(n)` is computed exactly by counting
//! the units in `Z/nZ`.  The range is bounded so Kani (CBMC) can
//! exhaustively check the symbolic `n` and `a`.

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(256)]
fn verify_eulers_theorem_bound() {
    let n: u32 = kani::any();
    let a: u32 = kani::any();
    // Restrict to small non-trivial moduli
    kani::assume(n >= 2 && n <= 64);
    // Ensure a is coprime to n
    kani::assume(gcd(a, n) == 1);
    // Compute Euler's totient φ(n) exactly for the bounded range:
    // the number of units k in 1..=n with gcd(k, n) = 1.
    let phi = totient(n);
    // Verify Euler's congruence a^φ(n) ≡ 1 (mod n)
    let lhs = mod_pow(a, phi, n);
    kani::assert(lhs == 1, "Euler's theorem: a^φ(n) ≡ 1 (mod n)");
}

/// Greatest common divisor by Euclid's algorithm (u32).
fn gcd(mut x: u32, mut y: u32) -> u32 {
    while y != 0 {
        let t = x % y;
        x = y;
        y = t;
    }
    x
}

/// Euler's totient φ(n): the count of units in `Z/nZ`, exact for the
/// bounded range `n ≤ 64` checked by this harness.
fn totient(n: u32) -> u32 {
    let mut count = 0u32;
    let mut k = 1u32;
    while k <= n {
        if gcd(k, n) == 1 {
            count += 1;
        }
        k += 1;
    }
    count
}

// Simple modular exponentiation for u32
fn mod_pow(mut base: u32, mut exp: u32, modu: u32) -> u32 {
    let mut result = 1u32;
    base = base % modu;
    while exp > 0 {
        if (exp & 1) == 1 {
            result = (result * base) % modu;
        }
        exp >>= 1;
        base = (base * base) % modu;
    }
    result
}
