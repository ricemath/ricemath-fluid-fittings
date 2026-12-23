//! Dependency-free plain scalar call timings; run the ignored test in release mode.

use core::hint::black_box;
use ricemath_fluid_fittings::{Float, change_k_basis, expansion_sudden, pressure_drop};
use std::{io::Write, time::Instant};

fn time(mut call: impl FnMut()) -> f64 {
    for _ in 0..10_000 {
        call();
    }
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..1_000_000 {
            call();
        }
        *sample = start.elapsed().as_secs_f64() * 1000.0;
    }
    samples.sort_by(f64::total_cmp);
    samples.get(3).copied().unwrap_or_default()
}

fn measure<T: Float>(precision: &str) -> Result<(), std::io::Error> {
    let a = T::from_f64(0.5);
    let b = T::from_f64(1.0);
    let c = T::from_f64(2.0);
    let expansion = time(|| {
        black_box(expansion_sudden(black_box(a), black_box(b))).ok();
    });
    let basis = time(|| {
        black_box(change_k_basis(black_box(a), black_box(b), black_box(c))).ok();
    });
    let pressure = time(|| {
        black_box(pressure_drop(black_box(a), black_box(b), black_box(c))).ok();
    });
    for (name, ns) in [
        ("expansion_sudden", expansion),
        ("change_k_basis", basis),
        ("pressure_drop", pressure),
    ] {
        writeln!(std::io::stdout(), "{name} | {precision} | {ns:.2}")?;
    }
    Ok(())
}

#[test]
#[ignore = "manual release benchmark"]
fn measurements() -> Result<(), std::io::Error> {
    measure::<f64>("f64")?;
    measure::<f32>("f32")
}
