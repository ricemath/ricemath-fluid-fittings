start: read src/nozzle.rs, valve.rs; plan: stub withdrawn fns to NoValue, rewrite cv_to_k, fix tests/fixtures, check_withdrawn.py, docs.
read valve/nozzle/flow; next: add withdrawn() in error.rs, stub plain fns + propagate, rewrite cv_to_k/k_to_cv, mass_flow nozzle meters
stubbed plain+propagate; valve rewritten; fixing imports/compile
src compiles; next: tests/, tools/, fixtures, docs, check_withdrawn
cargo test: fails in cobol_uncertain, doc_examples, flow, nozzle, orifice_more, + more; fixing tests
fixtures filtered by script /tmp/filt.py (rows of withdrawn removed); next fix tests nozzle flow valve etc, then MANIFEST, generators, spec, docs
fixed nozzle flow valve orifice_more tests; next: doc_examples, plain_api, sverif, uncertain*, cobol, new withdrawn test, check_withdrawn, spec, docs, MANIFEST
plain_api pins updated; fixing coverage check at tests/plain_api_unchanged.rs:285
sverif.rs partly edited; fixing remaining spots at lines ~886,1220,1340,1630-1730
sverif.rs mostly done; failing: documentation_spec_test_and_dataset_inventory (specs withdrawn), d5_d6 binding (languages). next specs
specs edited; fixing count 38/30 swap, check_specs skip withdrawn, report.md rows
need MANIFEST update + generator edits (gen_fixtures.py, fresh_points.py, gen_orifice_more.py, uncertain_reference.py); then new withdrawn test, check_withdrawn.py, docs, other failing tests (doc_examples, uncertain*, cobol)
manifest done; running full cargo test for remaining failures; then write tests/withdrawn_api.rs and check_withdrawn.py
withdrawn_api test + check_withdrawn body check done; remaining red: fixtures, replay_guard, uncertain*, lint_standard, doc_examples, cobol
