//! Tests of the batch functions: each lane equals the scalar function, bit for bit.

mod common;

use ricemath_fluid_fittings::{
    BatchError, Error, Float, batch_kernel, change_k_basis, change_k_basis_batch, expansion_sudden,
    expansion_sudden_batch, k_from_pressure_drop, k_from_pressure_drop_batch, pressure_drop,
    pressure_drop_batch,
};

type R<T> = Result<T, Error>;
type Batch3<T> = fn(&[T], &[T], &[T], &mut [R<T>]) -> Result<(), BatchError>;

fn same<T: Float>(a: R<T>, b: R<T>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (x, y) => x == y,
    }
}

fn blank<T: Float>(n: usize) -> Vec<R<T>> {
    vec![Err(Error::NoValue { reason: "blank" }); n]
}

fn one3<T: Float>(s: fn(T, T, T) -> R<T>, b: Batch3<T>, a: &[T]) -> R<T> {
    let mut out = blank::<T>(1);
    b(&a[..1], &a[1..2], &a[2..3], &mut out).unwrap();
    assert!(same(out[0], s(a[0], a[1], a[2])));
    out[0]
}

fn fixtures<T: Float>() {
    let rows = common::replay::<T, _>("expansion_sudden", |a| {
        let mut out = blank::<T>(1);
        expansion_sudden_batch(&a[..1], &a[1..2], &mut out).unwrap();
        assert!(same(out[0], expansion_sudden(a[0], a[1])));
        out[0]
    });
    assert!(rows.counts().0 > 0);
    common::replay::<T, _>("change_k_basis", |a| {
        one3(change_k_basis, change_k_basis_batch, a)
    });
    common::replay::<T, _>("pressure_drop", |a| {
        one3(pressure_drop, pressure_drop_batch, a)
    });
    common::replay::<T, _>("k_from_pressure_drop", |a| {
        one3(k_from_pressure_drop, k_from_pressure_drop_batch, a)
    });
}

#[test]
fn fixture_rows_f64() {
    fixtures::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixtures::<f32>();
}

fn lanes<T: Float>(n: usize, bad: usize) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mk = |s: f64| -> Vec<T> {
        (0..n)
            .map(|i| T::from_f64(s + 0.37 * f64::from(u8::try_from(i % 17).unwrap_or(0))))
            .collect()
    };
    let (mut k, rho, mut v) = (mk(1.0), mk(900.0), mk(0.5));
    if n > 3 {
        k[bad % n] = T::from_f64(f64::NAN);
        v[(bad + 1) % n] = T::from_f64(f64::INFINITY);
        v[(bad + 2) % n] = T::from_f64(-1.0e300) * T::from_f64(1.0e300);
    }
    (k, rho, v)
}

fn counts<T: Float>() {
    for n in [0, 1, 63, 64, 65, 200] {
        let (k, rho, v) = lanes::<T>(n, n / 2);
        let mut out = blank::<T>(n);
        pressure_drop_batch(&k, &rho, &v, &mut out).unwrap();
        let mut out2 = blank::<T>(n);
        expansion_sudden_batch(&k, &rho, &mut out2).unwrap();
        let mut out3 = blank::<T>(n);
        k_from_pressure_drop_batch(&k, &rho, &v, &mut out3).unwrap();
        let mut out4 = blank::<T>(n);
        change_k_basis_batch(&k, &rho, &v, &mut out4).unwrap();
        for i in 0..n {
            assert!(same(out[i], pressure_drop(k[i], rho[i], v[i])), "{n} {i}");
            assert!(same(out2[i], expansion_sudden(k[i], rho[i])), "{n} {i}");
            assert!(same(out3[i], k_from_pressure_drop(k[i], rho[i], v[i])));
            assert!(same(out4[i], change_k_basis(k[i], rho[i], v[i])));
        }
        if n > 3 {
            let bad = out.iter().filter(|r| r.is_err()).count();
            assert!((1..=3).contains(&bad), "bad lanes only: {bad}");
        }
    }
}

#[test]
fn lane_counts_f64() {
    counts::<f64>();
}

#[test]
fn lane_counts_f32() {
    counts::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let x = [1.0_f64, 2.0, 3.0];
    let y = [1.0_f64, 2.0];
    let mismatch = |found| Err(BatchError::LengthMismatch { expected: 3, found });
    let mut out = blank::<f64>(3);
    assert_eq!(expansion_sudden_batch(&x, &y, &mut out), mismatch(2));
    assert_eq!(change_k_basis_batch(&x, &x, &y, &mut out), mismatch(2));
    assert_eq!(pressure_drop_batch(&x, &y, &x, &mut out), mismatch(2));
    assert_eq!(
        k_from_pressure_drop_batch(&x, &x, &x, &mut out[..1]),
        mismatch(1)
    );
    let mut long = blank::<f64>(4);
    assert_eq!(pressure_drop_batch(&x, &x, &x, &mut long), mismatch(4));
    for r in out.iter().chain(long.iter()) {
        assert_eq!(*r, Err(Error::NoValue { reason: "blank" }));
    }
    assert!(
        BatchError::LengthMismatch {
            expected: 3,
            found: 2
        }
        .to_string()
        .contains('2')
    );
}

#[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
mod simd {
    use super::*;
    use ricemath_fluid_fittings::force_scalar_kernel;

    // Given a processor with AVX2 and the feature, the kernel is "avx2".
    #[test]
    fn kernel_follows_the_processor() {
        let want = if is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "scalar"
        };
        assert_eq!(batch_kernel(), want);
    }

    // The cases of this file run with the kernel of the processor, then with the scalar kernel.
    #[test]
    fn cases_with_both_kernels() {
        for forced in [false, true] {
            force_scalar_kernel(forced);
            assert_eq!(
                batch_kernel() == "scalar",
                forced || !is_x86_feature_detected!("avx2")
            );
            fixtures::<f64>();
            fixtures::<f32>();
            counts::<f64>();
            counts::<f32>();
        }
        force_scalar_kernel(false);
    }

    // Edge lanes: zero, signs, tiny and huge values, and results that overflow.
    #[test]
    fn edge_lanes_have_scalar_bits() {
        let v = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            1e-310,
            1e300,
            f64::MAX,
            f64::NAN,
            f64::INFINITY,
            0.1,
            3.0,
        ];
        for n in [1, 4, 5, 8, 11] {
            let pick =
                |s: usize| -> Vec<f64> { (0..n).map(|i| v[(i * 3 + s) % v.len()]).collect() };
            let (a, b, c) = (pick(0), pick(1), pick(2));
            let mut out = blank::<f64>(n);
            pressure_drop_batch(&a, &b, &c, &mut out).unwrap();
            for i in 0..n {
                assert!(same(out[i], pressure_drop(a[i], b[i], c[i])), "{n} {i}");
            }
            k_from_pressure_drop_batch(&a, &b, &c, &mut out).unwrap();
            for i in 0..n {
                assert!(
                    same(out[i], k_from_pressure_drop(a[i], b[i], c[i])),
                    "{n} {i}"
                );
            }
            change_k_basis_batch(&a, &b, &c, &mut out).unwrap();
            for i in 0..n {
                assert!(same(out[i], change_k_basis(a[i], b[i], c[i])), "{n} {i}");
            }
            expansion_sudden_batch(&a, &b, &mut out).unwrap();
            for i in 0..n {
                assert!(same(out[i], expansion_sudden(a[i], b[i])), "{n} {i}");
            }
        }
    }
}
