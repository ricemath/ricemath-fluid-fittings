//! Scenarios of `python/tests/features/pyo3_buffers.feature`.

mod common;

const PRELUDE: &str = r"
import array, inspect, sys
sys.path.insert(0, sys.argv[1])
from pyrmathfluidfittings import _functions, _native_pyo3 as n
";

/// The ctypes package has no slice function: every parameter is a scalar `float`. So the
/// buffer protocol has no subject, and both layers reject a buffer where a scalar is due.
#[test]
fn slice_inputs_through_the_buffer_protocol() -> Result<(), String> {
    let out = common::run_python(
        "buffers",
        &format!(
            "{PRELUDE}{}",
            r#"
slices = [
    name for name, f in _functions.EXPORTS.items()
    if any(p.annotation is not float for p in inspect.signature(f).parameters.values())
]
assert slices == [], slices
buffers = [bytes(8), bytearray(8), array.array("d", [0.5]), memoryview(array.array("d", [0.5]))]
for name, f in _functions.EXPORTS.items():
    count = len(inspect.signature(f).parameters)
    if not count:
        continue
    for buf in buffers:
        args = [0.5] * count
        args[-1] = buf
        for layer in (f, getattr(n, name)):
            try:
                layer(*args)
            except Exception:
                pass
            else:
                raise AssertionError((name, type(buf).__name__))
print("buffers ok")
"#
        ),
    )?;
    assert_eq!(out.trim(), "buffers ok");
    Ok(())
}

#[test]
fn gil_is_released_around_pure_math() -> Result<(), String> {
    let source = common::read(&common::package_dir().join("src").join("lib.rs"))?;
    for wrapped in [
        "py.detach(|| $path($($a),*))",
        "py.detach(|| -> f64 { $path() })",
        "py.detach(|| -> f32 { $path() })",
        "py.detach(|| $path($($conv($pre)?,)*",
    ] {
        assert!(source.contains(wrapped), "missing {wrapped}");
    }
    let out = common::run_python(
        "threads",
        &format!(
            "{PRELUDE}{}",
            r#"
import threading
cases = [
    ("orifice_coefficient", (0.1, 0.05, 1e5, 1)),
    ("mass_flow", (3, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0)),
    ("bend_rounded_f32", (0.1, 0.2, 45.0, 0.02)),
]
want = {name: _functions.EXPORTS[name](*args) for name, args in cases}
start = threading.Barrier(2)
bad = []
def work():
    start.wait()
    for _ in range(2000):
        for name, args in cases:
            if getattr(n, name)(*args) != want[name]:
                bad.append(name)
threads = [threading.Thread(target=work) for _ in range(2)]
for t in threads:
    t.start()
for t in threads:
    t.join()
assert not bad, bad[:5]
print("threads ok")
"#
        ),
    )?;
    assert_eq!(out.trim(), "threads ok");
    Ok(())
}
