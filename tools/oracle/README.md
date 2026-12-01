# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and fluids (the oracle environment of the
owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the input rules of each function, route O (mpmath at 60 digits of the method form) and route S (the plain form, the physical definitions or `findroot`, at 100 digits). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs, and the plain forms that the fixtures must reject. It sets the tolerance factor `k` of each function. It is not code under test. |
| `gen_fixtures.py` | Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It calls fluids (public functions only) for route X. It stops when routes O and S differ, when the mirror does not give a finite value where the oracle does, when a mirror value of an exact 0 is not 0, or when no row rejects a plain form. |

Run from the repository root (about 30 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
