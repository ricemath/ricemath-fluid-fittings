# Worker notes FFIT-CAPI-MUTANTS-19-CALL

Plan: read capi/src/lib.rs call() and copy_text(), write capi/tests/mutants_19_call.rs that kills the call mutant (Ok(Ok(Default)) skip of closure) and document the copy_text timeout in docs/mutants/capi-19-call.md. Then run gate.
- cargo not on PATH; using ~/.cargo/bin. Starting full mutants sweep.
- wrote capi/tests/mutants_19_call.rs; running it
- tests pass, clippy clean; running focused no_std mutant on line 64
- wrote docs/mutants/capi-19-call.md; waiting for full sweep, then gate
- 2026-12-07T13:51:21Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- full sweep: 49 mutants, 42 caught, 5 unviable, 1 missed (l64), 1 timeout (l139); gate running
- 2026-12-07T13:53:22Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T13:54:22Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T13:55:22Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T13:56:23Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T13:57:23Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T13:58:25Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T13:59:25Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- gate: GATE GREEN (exit 0); running repeat sweep
- 2026-12-07T14:00:56Z launcher: no commit for 60 s; 787 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T14:01:57Z launcher: no commit for 61 s; 849 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- 2026-12-07T14:02:58Z launcher: no commit for 60 s; 909 s elapsed. Files changed so far: capi/tests/mutants_19_call.rs, docs/mutants/capi-19-call.md, docs/worker-notes/demand-300b7fae35264eafb787fa27f08d2adb.md.
- repeat sweep same totals; done. Last line.
