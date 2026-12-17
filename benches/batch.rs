//! Dependency-free batch timings and checks of the published benchmark document.

use core::hint::black_box;
use ricemath_fluid_fittings::{
    BatchError, Error, Float, batch_kernel, change_k_basis, change_k_basis_batch, expansion_sudden,
    expansion_sudden_batch, k_from_pressure_drop, k_from_pressure_drop_batch, pressure_drop,
    pressure_drop_batch,
};
use std::{io::Write, time::Instant};

type Scalar<T> = fn(T, T, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

const FUNCTIONS: [&str; 4] = [
    "expansion_sudden_batch",
    "change_k_basis_batch",
    "pressure_drop_batch",
    "k_from_pressure_drop_batch",
];

// Given the published document, when parsed, then every function and size has three timings.
#[test]
fn benchmark_table_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 24);
    for name in FUNCTIONS {
        for precision in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let matching: Vec<_> = rows
                    .iter()
                    .filter(|row| {
                        let cells: Vec<_> = row.split('|').map(str::trim).collect();
                        cells.get(1) == Some(&format!("`{name}`").as_str())
                            && cells.get(2) == Some(&precision)
                            && cells.get(3) == Some(&size)
                    })
                    .collect();
                assert_eq!(matching.len(), 1, "{name} {precision} {size}");
                for row in matching {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    assert_eq!(cells.len(), 8);
                    for cell in cells.iter().skip(4).take(3) {
                        let timing: f64 = cell.parse()?;
                        assert!(timing.is_finite() && timing > 0.0);
                    }
                }
            }
        }
    }
    assert!(doc.contains("RICEMATH_FORCE_SCALAR=1"));
    assert!(doc.contains("--bench batch"));
    assert!(doc.contains("rustc 1."));
    assert!(doc.contains("Processor family:"));
    Ok(())
}

// Given the README, when read, then it explains activation and the lane bit guarantee.
#[test]
fn readme_explains_simd() -> Result<(), std::io::Error> {
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}

fn expansion<T: Float>(a: T, b: T, _: T) -> Result<T, Error> {
    expansion_sudden(a, b)
}

fn expansion_batch<T: Float>(
    a: &[T],
    b: &[T],
    _: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    expansion_sudden_batch(a, b, out)
}

fn time(mut run: impl FnMut(), iterations: u32) -> f64 {
    run();
    let mut samples = [0.0_f64; 5];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..iterations {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(iterations);
    }
    samples.sort_by(f64::total_cmp);
    samples.get(2).copied().unwrap_or_default()
}

fn measure<T: Float>(precision: &str) -> Result<(), Box<dyn core::error::Error>> {
    let functions: [(Scalar<T>, Batch<T>); 4] = [
        (expansion::<T>, expansion_batch::<T>),
        (change_k_basis::<T>, change_k_basis_batch::<T>),
        (pressure_drop::<T>, pressure_drop_batch::<T>),
        (k_from_pressure_drop::<T>, k_from_pressure_drop_batch::<T>),
    ];
    let mut stdout = std::io::stdout().lock();
    for (name, (scalar, batch)) in FUNCTIONS.iter().zip(functions) {
        for size in [64_u32, 1000, 100_000] {
            let a: Vec<_> = (0..size)
                .map(|i| T::from_f64(0.1 + f64::from(i % 31) * 0.01))
                .collect();
            let b = vec![T::from_f64(1.0); usize::try_from(size)?];
            let c = vec![T::from_f64(2.0); b.len()];
            let mut out = vec![Ok(T::ZERO); b.len()];
            let mut expected = out.clone();
            let iterations = (1_000_000 / size).max(10);
            let scalar_ns = time(
                || {
                    for (((&a, &b), &c), out) in black_box(&a)
                        .iter()
                        .zip(black_box(&b))
                        .zip(black_box(&c))
                        .zip(&mut expected)
                    {
                        *out = scalar(a, b, c);
                    }
                    black_box(&expected);
                },
                iterations,
            );
            batch(&a, &b, &c, &mut out)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            // Byte-equivalent success values and equal errors before timing the batch.
            for (actual, expected) in out.iter().zip(&expected) {
                match (actual, expected) {
                    (Ok(actual), Ok(expected)) => {
                        assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
                    }
                    _ => assert_eq!(actual, expected),
                }
            }
            let batch_ns = time(
                || {
                    black_box(batch(black_box(&a), black_box(&b), black_box(&c), &mut out)).ok();
                    black_box(&out);
                },
                iterations,
            );
            writeln!(
                stdout,
                "| `{name}` | {precision} | {size} | {scalar_ns:.2} | {batch_ns:.2} |"
            )?;
        }
    }
    Ok(())
}

// Given valid slices, when measured in release mode, then scalar and batch times are printed.
#[test]
#[ignore = "manual release benchmark; the gate checks the document without timing"]
fn measurements() -> Result<(), Box<dyn core::error::Error>> {
    writeln!(std::io::stdout(), "Kernel: {}", batch_kernel())?;
    measure::<f32>("f32")?;
    measure::<f64>("f64")
}
