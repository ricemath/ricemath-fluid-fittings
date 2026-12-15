Run notes: the merge already brought the POD sections, perl/t/22-pod.t and the MANIFEST entry.
Checked: all 13 =head1 sections are present in order; `prove -l t/22-pod.t` passes (399 tests).
tools/gate.sh needs approval in this sandbox, so I did not run it. The launcher must run it.
No source change made.
