# Methods: batch (src/batch/)

## batch_kernel

Tells which code path the batch functions use. It returns a fixed text: "neon" when the crate is built with the `simd` feature on aarch64 and the check `simd::available()` is true, and "scalar" in every other case. There is no calculation, no input and no error.
