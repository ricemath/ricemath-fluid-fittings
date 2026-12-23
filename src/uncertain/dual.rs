//! A value with its exact partial derivatives (forward mode), used by the `_u` functions.

use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value `v` and the partial derivatives `d` with respect to the `N` inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Dual<const N: usize> {
    pub v: f64,
    pub d: [f64; N],
}

impl<const N: usize> Dual<N> {
    /// A constant.
    pub(crate) const fn k(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }

    /// The inputs as variables: the derivative of input `i` is 1 in slot `i`.
    pub(crate) fn vars(x: &[f64; N]) -> [Self; N] {
        let mut out = [Self::k(0.0); N];
        for (i, (o, v)) in out.iter_mut().zip(x).enumerate() {
            o.v = *v;
            if let Some(slot) = o.d.get_mut(i) {
                *slot = 1.0;
            }
        }
        out
    }

    /// Applies the chain rule: the value `f` and the factor `df`.
    fn chain(self, f: f64, df: f64) -> Self {
        let mut d = self.d;
        for s in &mut d {
            *s *= df;
        }
        Self { v: f, d }
    }

    pub(crate) fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        self.chain(r, 0.5 / r)
    }

    pub(crate) fn sin(self) -> Self {
        self.chain(libm::sin(self.v), libm::cos(self.v))
    }

    pub(crate) fn cos(self) -> Self {
        self.chain(libm::cos(self.v), -libm::sin(self.v))
    }

    pub(crate) fn tan(self) -> Self {
        let t = libm::tan(self.v);
        self.chain(t, 1.0 + t * t)
    }

    /// `self^e` for a constant exponent.
    pub(crate) fn powf(self, e: f64) -> Self {
        self.chain(libm::pow(self.v, e), e * libm::pow(self.v, e - 1.0))
    }

    /// `self^e` for a variable exponent: `d = v^e (e' ln(v) + e v' / v)`.
    pub(crate) fn pow(self, e: Self) -> Self {
        let p = libm::pow(self.v, e.v);
        let ln = libm::log(self.v);
        let mut d = [0.0; N];
        for ((o, b), x) in d.iter_mut().zip(&self.d).zip(&e.d) {
            *o = p * (x * ln + e.v * b / self.v);
        }
        Self { v: p, d }
    }

    /// True when the value and every derivative are finite.
    pub(crate) fn is_finite(&self) -> bool {
        self.v.is_finite() && self.d.iter().all(|x| x.is_finite())
    }

    fn product(self, o: Self) -> Self {
        let (a, b) = (self.v, o.v);
        self.zip(o, a * b, |da, db| da * b + a * db)
    }

    fn quotient(self, o: Self) -> Self {
        let (a, b) = (self.v, o.v);
        self.zip(o, a / b, |da, db| (da * b - a * db) / (b * b))
    }

    fn zip(self, o: Self, v: f64, f: impl Fn(f64, f64) -> f64) -> Self {
        let mut d = [0.0; N];
        for ((s, a), b) in d.iter_mut().zip(&self.d).zip(&o.d) {
            *s = f(*a, *b);
        }
        Self { v, d }
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        self.zip(o, self.v + o.v, |a, b| a + b)
    }
}

impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self.zip(o, self.v - o.v, |a, b| a - b)
    }
}

impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.product(o)
    }
}

impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        self.quotient(o)
    }
}

impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::k(0.0) - self
    }
}

impl<const N: usize> Add<f64> for Dual<N> {
    type Output = Self;
    fn add(self, o: f64) -> Self {
        self + Self::k(o)
    }
}

impl<const N: usize> Sub<f64> for Dual<N> {
    type Output = Self;
    fn sub(self, o: f64) -> Self {
        self - Self::k(o)
    }
}

impl<const N: usize> Mul<f64> for Dual<N> {
    type Output = Self;
    fn mul(self, o: f64) -> Self {
        self * Self::k(o)
    }
}

impl<const N: usize> Div<f64> for Dual<N> {
    type Output = Self;
    fn div(self, o: f64) -> Self {
        self / Self::k(o)
    }
}
