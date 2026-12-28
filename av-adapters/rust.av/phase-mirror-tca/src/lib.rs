//! Air-gapped Phase Mirror TCA prime-lattice extractor and zeta-weighted conjunction sieve.
//! ADR-0287 / PLAN-PHASE-MIRROR-TCA-01.

/// Fail-closed validation error for CDM ingestion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CdmError {
    EmptyEventId,
    InvalidTimestamp(String),
    NonFiniteMetric,
    NegativeMissDistance,
}

/// Minimal CDM event record for TCA residual extraction.
#[derive(Debug, Clone, PartialEq)]
pub struct CdmEvent {
    pub event_id: String,
    /// TCA in integer seconds since Unix epoch.
    pub tca_epoch_secs: i64,
    /// Minimum miss distance in meters.
    pub miss_distance_m: f64,
}

impl CdmEvent {
    /// Constructs a validated `CdmEvent`, failing closed on invalid inputs.
    pub fn new(event_id: impl Into<String>, tca_epoch_secs: i64, miss_distance_m: f64) -> Result<Self, CdmError> {
        let event_id = event_id.into();
        if event_id.trim().is_empty() {
            return Err(CdmError::EmptyEventId);
        }
        if tca_epoch_secs < 0 {
            return Err(CdmError::InvalidTimestamp("negative epoch".to_string()));
        }
        if !miss_distance_m.is_finite() {
            return Err(CdmError::NonFiniteMetric);
        }
        if miss_distance_m < 0.0 {
            return Err(CdmError::NegativeMissDistance);
        }
        Ok(Self {
            event_id,
            tca_epoch_secs,
            miss_distance_m,
        })
    }

    /// Sub-hour residual in seconds `[0, 3600)`.
    pub fn subhour_residual_secs(&self) -> u64 {
        (self.tca_epoch_secs.rem_euclid(3600)) as u64
    }
}

/// Sieve of Eratosthenes up to `limit` (inclusive).
pub fn prime_sieve(limit: usize) -> Vec<usize> {
    if limit < 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p = 2;
    while p * p <= limit {
        if is_prime[p] {
            let mut m = p * p;
            while m <= limit {
                is_prime[m] = false;
                m += p;
            }
        }
        p += 1;
    }
    is_prime
        .into_iter()
        .enumerate()
        .filter_map(|(i, ok)| if ok { Some(i) } else { None })
        .collect()
}

/// Zeta-derived window weight for prime `p` at exponent `s` (default `s = 2.0`).
pub fn zeta_weight(p: usize, s: f64) -> f64 {
    if p < 2 {
        return 0.0;
    }
    (p as f64).powf(-s)
}

/// Deterministic Poisson-like null sequence seeded directly from `primes`.
pub fn deterministic_poisson_null(primes: &[usize], count: usize) -> Vec<u64> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for &p in primes {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(p as u64 ^ 0xA5A5_5A5A);
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        // SplitMix64 step
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        out.push(z % 3600);
    }
    out
}

/// Computes the zeta-weighted prime-lattice score over sub-hour residuals `[0, 3600)`.
pub fn prime_lattice_score(residuals: &[u64], primes: &[usize], s: f64) -> f64 {
    if residuals.is_empty() || primes.is_empty() {
        return 0.0;
    }
    let mut score = 0.0;
    for &r in residuals {
        for &p in primes {
            if r % (p as u64) == 0 {
                score += zeta_weight(p, s);
            }
        }
    }
    score / (residuals.len() as f64)
}

/// Applies intentional hour-bin quantization (rounds TCA down to nearest 3600s)
/// matching public CDM deduplication keying.
pub fn quantize_hour_bins(events: &[CdmEvent]) -> Vec<CdmEvent> {
    events
        .iter()
        .map(|e| CdmEvent {
            event_id: e.event_id.clone(),
            tca_epoch_secs: (e.tca_epoch_secs / 3600) * 3600,
            miss_distance_m: e.miss_distance_m,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_closed_validation() {
        assert_eq!(CdmEvent::new("", 100, 10.0), Err(CdmError::EmptyEventId));
        assert!(matches!(CdmEvent::new("e1", -1, 10.0), Err(CdmError::InvalidTimestamp(_))));
        assert_eq!(CdmEvent::new("e1", 100, f64::NAN), Err(CdmError::NonFiniteMetric));
        assert_eq!(CdmEvent::new("e1", 100, -5.0), Err(CdmError::NegativeMissDistance));
    }

    #[test]
    fn prime_clustered_beats_deterministic_poisson_null() {
        let primes = prime_sieve(29);
        let null_residuals = deterministic_poisson_null(&primes, 500);
        let null_score = prime_lattice_score(&null_residuals, &primes, 2.0);

        // Synthetic prime-clustered residuals (multiples of 2, 3, 5, 7)
        let clustered: Vec<u64> = (0..500).map(|i| ((i * 210) % 3600) as u64).collect();
        let clustered_score = prime_lattice_score(&clustered, &primes, 2.0);

        assert!(
            clustered_score > null_score,
            "expected clustered_score ({clustered_score}) > null_score ({null_score})"
        );
    }

    #[test]
    fn planted_defect_hour_bin_quantization_detected() {
        let events: Vec<CdmEvent> = (0..100)
            .map(|i| CdmEvent::new(format!("cdm-{i}"), 1_700_000_000 + i * 37, 250.0).unwrap())
            .collect();
        let raw_residuals: Vec<u64> = events.iter().map(|e| e.subhour_residual_secs()).collect();
        assert!(raw_residuals.iter().any(|&r| r != 0));

        let quantized = quantize_hour_bins(&events);
        let q_residuals: Vec<u64> = quantized.iter().map(|e| e.subhour_residual_secs()).collect();
        assert!(q_residuals.iter().all(|&r| r == 0), "hour-bin quantization must collapse all sub-hour residuals to 0");
    }
}
