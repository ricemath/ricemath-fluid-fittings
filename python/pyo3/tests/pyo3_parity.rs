//! Scenarios of `python/tests/features/pyo3_parity.feature`.

mod common;

/// Puts the develop-mode package first on `sys.path` and imports both layers.
const PRELUDE: &str = r#"
import ast, inspect, math, sys
sys.path.insert(0, sys.argv[1])
from pyrmathfluidfittings import _errors, _functions, _native, _native_pyo3 as n

def params(f):
    return [(p.name, p.kind, p.default) for p in inspect.signature(f).parameters.values()]

ERRORS = sorted(k for k in vars(_errors) if k.endswith("Error"))
FUNCS = sorted(k for k in n.__all__ if not k.endswith("Error") and not k.startswith("_"))
"#;

fn run(tag: &str, body: &str) -> Result<String, String> {
    common::run_python(tag, &format!("{PRELUDE}{body}"))
}

#[test]
fn public_names_have_equal_signatures_and_error_classes() -> Result<(), String> {
    let out = run(
        "parity-names",
        r#"
assert sorted(_functions.EXPORTS) == FUNCS, set(_functions.EXPORTS) ^ set(FUNCS)
for name, f in _functions.EXPORTS.items():
    assert params(f) == params(getattr(n, name)), name
for name in ERRORS + ["LibraryNotFoundError"]:
    c = getattr(_errors, name, None) or getattr(_native, name)
    p = getattr(n, name)
    assert [b.__name__ for b in c.__mro__] == [b.__name__ for b in p.__mro__], name
# The same inputs give the same bits or the same error class, status, field and reason.
VALUES = [-1.0, 0.0, 0.3, 1.0, 2.5, 90.0, 1e5, 1e300, math.nan, math.inf, -math.inf, 7.0]
def outcome(f, args):
    try:
        return ("ok", repr(f(*args)))
    except _errors.FluidFittingsError as e:
        return ("err", type(e).__name__, e.status, e.name, e.reason, e.position)
    except n.FluidFittingsError as e:
        return ("err", type(e).__name__, e.status, e.name, e.reason, e.position)
    except (ValueError, OverflowError) as e:
        return ("exc", type(e).__name__)
calls = errors = 0
for name, f in _functions.EXPORTS.items():
    g = getattr(n, name)
    count = len(params(f))
    for base in (0.05, 0.5, 2.0, 1e4):
        for pos in range(count):
            for v in VALUES:
                args = [base * (1 + i) for i in range(count)]
                args[pos] = v
                a, b = outcome(f, args), outcome(g, args)
                assert a == b, (name, args, a, b)
                calls += 1
                errors += a[0] != "ok"
        a, b = outcome(f, [base] * count), outcome(g, [base] * count)
        assert a == b, (name, base, a, b)
assert calls > 5000 and errors > 500, (calls, errors)
print("parity", calls, errors)
"#,
    )?;
    assert!(out.starts_with("parity "), "{out}");
    Ok(())
}

#[test]
fn f64_and_f32_forms_match_the_ctypes_package() -> Result<(), String> {
    let out = run(
        "parity-forms",
        r#"
bases = set(_functions.PUBLIC)
want = {b + s for b in bases for s in ("", "_f32")}
assert set(FUNCS) == want, set(FUNCS) ^ want
for name in FUNCS:
    stem = name.removesuffix("_f32")
    assert stem in bases, name
# The f32 form rounds to binary32, the f64 form does not.
x = n.expansion_sudden(0.1, 0.3)
y = n.expansion_sudden_f32(0.1, 0.3)
assert y == _functions.EXPORTS["expansion_sudden_f32"](0.1, 0.3)
import struct
assert struct.unpack("f", struct.pack("f", y))[0] == y
assert x == _functions.EXPORTS["expansion_sudden"](0.1, 0.3)
print("forms", len(FUNCS))
"#,
    )?;
    assert_eq!(out.trim(), "forms 76");
    Ok(())
}

#[test]
fn stubs_match_the_compiled_module() -> Result<(), String> {
    let stub = common::read(
        &common::repo_root()
            .join("python")
            .join("pyrmathfluidfittings")
            .join("_native_pyo3.pyi"),
    )?;
    assert!(!stub.contains("'''"), "the stub holds a triple quote");
    let body = STUB_CHECK.replace("STUB_TEXT", &stub);
    let out = run("parity-stubs", &body)?;
    assert_eq!(out.trim(), "stubs 78 8");
    Ok(())
}

/// Checks the stub text `STUB_TEXT` against the runtime module.
const STUB_CHECK: &str = r#"
STUB = r'''STUB_TEXT'''
tree = ast.parse(STUB)
defs = {d.name: d for d in tree.body if isinstance(d, ast.FunctionDef)}
classes = {c.name: [ast.unparse(b) for b in c.bases] for c in tree.body if isinstance(c, ast.ClassDef)}
runtime = {k for k in n.__all__ if k != "__version__"} | {"raise_status", "raise_rust_error"}
assert set(defs) | set(classes) == runtime, (set(defs) | set(classes)) ^ runtime
for name, d in defs.items():
    want = [a.arg for a in d.args.args]
    got = [p[0] for p in params(getattr(n, name))]
    assert want == got, (name, want, got)
    assert all(p[1] == inspect.Parameter.POSITIONAL_OR_KEYWORD for p in params(getattr(n, name))), name
    assert not d.args.defaults, name
for name, bases in classes.items():
    assert bases == [b.__name__ for b in getattr(n, name).__bases__], (name, bases)
print("stubs", len(defs), len(classes))
"#;
