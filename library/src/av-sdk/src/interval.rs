use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Neg, Sub};

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 { 1 } else { a }
}

/// Exact rational number `num / den` with `den > 0` and `gcd(|num|, den) == 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    pub num: i128,
    pub den: i128,
}

impl Rational {
    pub fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "denominator must be non-zero");
        let (n, d) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd(n, d);
        Self { num: n / g, den: d / g }
    }

    pub fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    pub fn abs(self) -> Self {
        Self { num: self.num.abs(), den: self.den }
    }

    pub fn min(self, other: Self) -> Self {
        if self <= other { self } else { other }
    }

    pub fn max(self, other: Self) -> Self {
        if self >= other { self } else { other }
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.num * other.den).cmp(&(other.num * self.den))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Neg for Rational {
    type Output = Self;
    fn neg(self) -> Self {
        Self { num: -self.num, den: self.den }
    }
}

impl Add for Rational {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }
}

impl Sub for Rational {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }
}

impl Mul for Rational {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.num, self.den * rhs.den)
    }
}

impl Div for Rational {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        assert!(rhs.num != 0, "division by zero");
        Self::new(self.num * rhs.den, self.den * rhs.num)
    }
}

/// Exact rational interval `[lo, hi]` with invariant `lo <= hi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub lo: Rational,
    pub hi: Rational,
}

impl Interval {
    pub fn new(lo: Rational, hi: Rational) -> Self {
        assert!(lo <= hi, "interval invariant violated: lo > hi");
        Self { lo, hi }
    }

    pub fn point(x: Rational) -> Self {
        Self { lo: x, hi: x }
    }

    pub fn width(&self) -> Rational {
        self.hi - self.lo
    }

    pub fn contains(&self, x: Rational) -> bool {
        self.lo <= x && x <= self.hi
    }

    pub fn add(self, rhs: Self) -> Self {
        Self::new(self.lo + rhs.lo, self.hi + rhs.hi)
    }

    pub fn mul(self, rhs: Self) -> Self {
        let products = [
            self.lo * rhs.lo,
            self.lo * rhs.hi,
            self.hi * rhs.lo,
            self.hi * rhs.hi,
        ];
        let lo = products.into_iter().min().unwrap();
        let hi = products.into_iter().max().unwrap();
        Self::new(lo, hi)
    }
}

/// Rational interval enclosure for `sin(x)` with proven width `hi - lo <= eps`.
pub fn sin_enclosure(x: Rational, eps: Rational) -> Interval {
    assert!(eps > Rational::from_int(0), "eps must be positive");
    if x == Rational::from_int(0) {
        return Interval::point(Rational::from_int(0));
    }
    let sign = if x < Rational::from_int(0) { -1 } else { 1 };
    let ax = x.abs();
    let mut sum = Rational::from_int(0);
    let mut term = ax;
    let mut k: i128 = 0;
    loop {
        let next_sum = sum + term;
        let lo = sum.min(next_sum).max(Rational::from_int(-1));
        let hi = sum.max(next_sum).min(Rational::from_int(1));
        if hi - lo <= eps {
            let iv = Interval::new(lo, hi);
            return if sign < 0 {
                Interval::new(-iv.hi, -iv.lo)
            } else {
                iv
            };
        }
        sum = next_sum;
        k += 1;
        let denom = Rational::from_int((2 * k) * (2 * k + 1));
        term = -(term * ax * ax) / denom;
    }
}

/// Rational interval enclosure for `cos(x)` with proven width `hi - lo <= eps`.
pub fn cos_enclosure(x: Rational, eps: Rational) -> Interval {
    assert!(eps > Rational::from_int(0), "eps must be positive");
    if x == Rational::from_int(0) {
        return Interval::point(Rational::from_int(1));
    }
    let ax = x.abs();
    let mut sum = Rational::from_int(0);
    let mut term = Rational::from_int(1);
    let mut k: i128 = 0;
    loop {
        let next_sum = sum + term;
        let lo = sum.min(next_sum).max(Rational::from_int(-1));
        let hi = sum.max(next_sum).min(Rational::from_int(1));
        if hi - lo <= eps {
            return Interval::new(lo, hi);
        }
        sum = next_sum;
        k += 1;
        let denom = Rational::from_int((2 * k - 1) * (2 * k));
        term = -(term * ax * ax) / denom;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sin_cos_exact_zero() {
        let eps = Rational::new(1, 1000);
        let s = sin_enclosure(Rational::from_int(0), eps);
        let c = cos_enclosure(Rational::from_int(0), eps);
        assert_eq!(s, Interval::point(Rational::from_int(0)));
        assert_eq!(c, Interval::point(Rational::from_int(1)));
    }

    #[test]
    fn test_enclosure_width_and_pythagorean_identity() {
        let eps = Rational::new(1, 10000);
        for (num, den) in [(1, 2), (1, 1), (-1, 2), (3, 4)] {
            let x = Rational::new(num, den);
            let s = sin_enclosure(x, eps);
            let c = cos_enclosure(x, eps);
            assert!(s.lo <= s.hi);
            assert!(c.lo <= c.hi);
            assert!(s.width() <= eps, "sin width {} > eps", s.width().num);
            assert!(c.width() <= eps, "cos width {} > eps", c.width().num);
            let pyth = s.mul(s).add(c.mul(c));
            assert!(pyth.contains(Rational::from_int(1)), "sin^2+cos^2 must contain 1");
        }
    }
}
