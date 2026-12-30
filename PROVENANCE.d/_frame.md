# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| fluids (Caleb Bell) | 1.3.1 | MIT | call only | route X values, by calls of its public functions and `inspect.signature`; its source and docstrings were not read |
| scipy | 1.18.1 | BSD-3-Clause | - | installed with the oracle packages; not used |
| Rennels, D. C. and Hudson, H. M., Pipe Flow (Wiley, 2012) | as published | copyright | not read | the fitting correlations as the seed author recalls them (`read: none`); no table copied |
| Idelchik, I. E., Handbook of Hydraulic Resistance | any edition | copyright | not read | the angled entrance as recalled (`read: none`) |
| Crane Technical Paper 410 | any edition | copyright | not read | named by the plan; its `K` and `ft` tables are book data (R4-8) and are not in this crate |
| ISO 5167-1, -2, -3:2003 | 2003 | copyright (ISO) | closed | a paid standard; not a source (AGENTS.md rule 7, owner decision of 2026-12-25) |
| Reader-Harris and Sattary, NSFMW 1996, paper 24; Reader-Harris, NSFMW 1998, paper 22; Reader-Harris, Hodges and Rushworth, NSFMW 2008, paper 12 (https://nfogm.no) | as published | copyright of the authors; the formula only | read directly | the orifice coefficient, the orifice expansibility, the flow equation; no text, table or figure copied |
| NASA KSC-STD-Z-0017 | 2014 | US government publication | read directly | the orifice loss coefficient (eq. 20) and Cv to K (eq. 1) |
| 40 CFR 1065.640 | current | US government publication (public domain) | read directly | the nozzle expansibility (eq. 1065.640-6 and -7) |
<!-- parts -->

Values: fluids 1.3.1, mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4) were installed in the oracle
environment of the owner. The generator calls these packages for values. Their source code was not read. A
copy of the fluids source exists on the development host; it was not opened.

The Rust code is written new from the formulas: the definitions of `K`, Kv and Cv with the exact units, the
Borda-Carnot loss, and the correlations of the stub docs. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of fluids or of any GPL or LGPL
library while writing this repository, and did not read Crane TP-410, Idelchik, Rennels and Hudson or ISO
5167. Nothing was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/release-ci.yml | 2026-12-20 | df8fada7bfd0d2a1db1da17ad87ca76667f0a3b75bec23892f6b36eb9f967a89 | docs/sources/ci-template/release-ci.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/wheels.yml | 2026-12-20 | 626d48c36c4c6a75f199252cea134537c4fbcc4270ebd422bc21bd75dbe2bc60 | docs/sources/ci-template/wheels.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/c-release.yml | 2026-12-20 | f35b66fda1878580f64a2296230483306b46e8f23689a9b72e1a2ab8f22b9a9d | docs/sources/ci-template/c-release.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-20 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

Withdrawn: no source is listed for the withdrawn functions (see docs/WITHDRAWN.md). They have no code and no fixture rows.
