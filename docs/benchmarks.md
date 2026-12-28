# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
Measured on 2026-12-15. These results cover AVX2. NEON was not measured.
The build uses the default release profile and no extra target flags.

Each cell is nanoseconds per call for the full slice, not per element.
The scalar loop and both batch modes write the same `Result` output layout.
The scalar loop column comes from the forced scalar run.
The SIMD column comes from a separate run with the same inputs.

| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |
|---|---|---|---|---|---|
| `expansion_sudden_batch` | f32 | 64 | 885.41 | 814.21 | 1288.97 |
| `expansion_sudden_batch` | f32 | 1000 | 13564.14 | 12649.02 | 22038.72 |
| `expansion_sudden_batch` | f32 | 100000 | 1445334.30 | 1264133.00 | 3161700.00 |
| `change_k_basis_batch` | f32 | 64 | 962.55 | 853.60 | 1676.98 |
| `change_k_basis_batch` | f32 | 1000 | 12563.98 | 13629.23 | 25755.47 |
| `change_k_basis_batch` | f32 | 100000 | 1611366.50 | 1647814.30 | 2839799.70 |
| `pressure_drop_batch` | f32 | 64 | 814.27 | 825.59 | 1607.95 |
| `pressure_drop_batch` | f32 | 1000 | 12254.11 | 12449.41 | 26519.85 |
| `pressure_drop_batch` | f32 | 100000 | 1553373.40 | 1446760.20 | 2783887.10 |
| `k_from_pressure_drop_batch` | f32 | 64 | 838.40 | 871.92 | 1713.12 |
| `k_from_pressure_drop_batch` | f32 | 1000 | 11568.90 | 11986.88 | 25949.03 |
| `k_from_pressure_drop_batch` | f32 | 100000 | 1461314.20 | 1298191.60 | 2467369.40 |
| `expansion_sudden_batch` | f64 | 64 | 951.98 | 620.18 | 1289.40 |
| `expansion_sudden_batch` | f64 | 1000 | 15018.03 | 10396.65 | 12147.76 |
| `expansion_sudden_batch` | f64 | 100000 | 1566673.80 | 1040106.90 | 1375600.90 |
| `change_k_basis_batch` | f64 | 64 | 939.68 | 845.06 | 1070.36 |
| `change_k_basis_batch` | f64 | 1000 | 14360.34 | 14113.09 | 22827.94 |
| `change_k_basis_batch` | f64 | 100000 | 1349158.40 | 1772240.70 | 2349429.20 |
| `pressure_drop_batch` | f64 | 64 | 924.78 | 852.63 | 1328.53 |
| `pressure_drop_batch` | f64 | 1000 | 12709.46 | 13648.81 | 19077.29 |
| `pressure_drop_batch` | f64 | 100000 | 1566220.60 | 1597162.60 | 1701035.70 |
| `k_from_pressure_drop_batch` | f64 | 64 | 942.77 | 890.94 | 1293.01 |
| `k_from_pressure_drop_batch` | f64 | 1000 | 15495.38 | 16849.18 | 17638.05 |
| `k_from_pressure_drop_batch` | f64 | 100000 | 1794926.50 | 1784612.00 | 1386095.60 |

Repair (2026-12-27). Median of five samples per cell, run on the same machine as the table; the
AVX2 column below is the batch before this change, measured again at the same time (ns per call).
Times vary by about 20 percent between runs on this shared machine.

| Function | Type | 1000 elements: plain batch (ns) | 1000 elements: AVX2 batch (ns) |
|---|---|---|---|
| expansion_sudden_batch | f32 | 13223.54 | 20379.60 |
| change_k_basis_batch | f32 | 14442.07 | 20111.92 |
| pressure_drop_batch | f32 | 13330.26 | 19822.26 |
| k_from_pressure_drop_batch | f32 | 13192.52 | 16934.83 |
| expansion_sudden_batch | f64 | 14856.22 | 14561.54 |
| change_k_basis_batch | f64 | 16731.96 | 16318.05 |
| pressure_drop_batch | f64 | 8917.34 | 9186.97 |
| k_from_pressure_drop_batch | f64 | 10804.43 | 13780.71 |

Cause: the arithmetic of one element is tiny (a few multiplications), but each element still needs
the scalar input checks and a `Result` store of several words. The AVX2 kernel added a vector step, a
copy through an array and `T::from_f64` for each lane, and then ran the same checks as the scalar function.
Vector arithmetic could not remove the checks or the `Result` writes, which cost more than the arithmetic
(cause c of the task). No kernel was faster than the plain loop at 1000 elements (f64 differences are
inside the noise), so no kernel keeps an AVX2 path. On x86-64 the batch functions use the scalar kernel and
`batch_kernel()` gives `scalar`. The AVX2 SIMD column of the first table is therefore history. The
public functions and the feature `simd` stay. NEON was not measured and is unchanged.

To repeat from the repository root:

```sh
rustc --version
RICEMATH_FORCE_SCALAR=1 nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch measurements -- --ignored --nocapture
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch measurements -- --ignored --nocapture
```

The first command with Cargo builds the scalar batch mode.
The next command rebuilds without the scalar override. Keep that variable unset
in the shell for the second run. Check the printed `Kernel` line: it must say
`avx2` or `neon` for a SIMD measurement. A `scalar` line means fallback was used.
The override is read at build time. It is not a runtime switch.
Each run prints its own scalar loop and batch columns.
Use the loop and batch columns from the first run, and the batch column from
the second run, to make the table above.

The harness needs no new dependency. It uses the Rust test runner in release mode.
It measures both f32 and f64. Inputs are valid, finite, positive values.
The first input cycles from 0.10 to 0.40 in steps of 0.01.
The second input is 1.0. The third input is 2.0 where needed.
All arrays and output buffers are allocated before the timer starts.
Each path runs once to warm up, then takes five samples.
Each sample repeats the call `max(10, 1000000 / elements)` times.
The table gives the median sample time per call.
The timer includes input checks, dispatch, and output writes.
Input and output barriers keep the compiler from dropping the work.
Before timing a batch, the harness checks each result against the scalar loop.
Successful values must have the same bits. Errors must be equal.

To check the table format and README instructions without measuring:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

## Plain scalar calls before uncertainty wrappers

Measured on 2026-12-23 at source head `f308356bd`, using
`rustc 1.100.1 (20ddd0171 2026-11-25)`, the default release profile, default
features and no extra target flags. No library source changes accompany this baseline.

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls measurements -- --ignored --nocapture
```

| Function | Type | Nanoseconds per call |
|---|---|---|
| expansion_sudden | f64 | 7.79 |
| change_k_basis | f64 | 9.41 |
| pressure_drop | f64 | 7.75 |
| expansion_sudden | f32 | 11.33 |
| change_k_basis | f32 | 8.24 |
| pressure_drop | f32 | 6.36 |

These three common scalar operations cover geometry, reference-basis conversion and
pressure calculation. The repository has no usage telemetry; this is a representative
selection from the existing batch benchmark, not a measured popularity ranking.
The harness warms each path with 10,000 calls, then records seven samples of
1,000,000 calls and reports the median in nanoseconds per call. Inputs and returned
Results pass through compiler barriers. Inputs are a=0.5, b=1, c=2, where the
third input applies to basis and pressure. Timing includes the normal input checks
and Result handling; it allocates no input buffers. Clock resolution, loop overhead
and system load affect these short calls. The numbers are a baseline, not a speed guarantee.
