# Methods: batch (src/batch/)

## batch_kernel

Tells which code path the batch functions use. It returns a fixed text: "avx2" or "neon" when the crate is built with the `simd` feature and the run-time check `simd::available()` is true (neon on aarch64, avx2 otherwise), and "scalar" in every other case. There is no calculation, no input and no error.
