//! Optional SIMD dispatch. Scalar functions define the result of each lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[derive(Clone, Copy)]
pub(crate) enum Op {
    Expansion,
    Basis,
    Pressure,
    Inverse,
}

impl Op {
    pub(crate) fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Basis,
            2 => Self::Pressure,
            _ => Self::Inverse,
        }
    }
}

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2") && std::env::var_os("RICEMATH_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        false
    }
}

pub(crate) fn run<T: crate::Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, crate::Error>],
    op: Op,
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        return x86_64::run(a, b, c, out, op);
    }
    let _ = (a, b, c, out, op);
    0
}
