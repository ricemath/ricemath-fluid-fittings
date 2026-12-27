# Worker notes: FFIT-PERL-PAGE-EXAMPLES-RUN-AS-THEY-ARE

- Plan: (1) in docs/perl.md add the `use Math::RiceMath::FluidFittings qw(...);` line to every example with an output that lacks it; (2) remove the 8 withdrawn example blocks + outputs and add the "Withdrawn:" first line to their sections; (3) in perl/t/20-docs.t drop the %withdrawn exemption so every example runs as written; (4) run prove on perl/t and the gate.
- Reason: the examples must run when copied; the test must not add any line to an example.
