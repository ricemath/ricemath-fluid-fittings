I will add tests for the surviving C API call mutant within the assigned file set.
I will inspect the copy_text timeout mutation and document whether its loop is bounded.
I will first demonstrate the new test fails without the behavior it checks, then restore the code.
I will run focused Rust tests and the declared project gate without changing production code.
The survivor is the cfg(not(feature = "std")) call body; default tests cannot exercise it. I will verify the new exported-call tests in both feature modes. The copy_text deletion makes index zero an infinite fixed point. Initial mutation command needed target/ created first; retry started.
Added exported expansion tests for both float types and a report explaining configuration equivalence. Existing prior-row evidence confirms the exact no_std replacement lacks a required Default bound; I will independently compile it and link the new tests against the real no_std rlib.
The focused tests initially failed because reversed diameters report the first argument (257), not the second (513); corrected that expectation from the documented core rule. Mutation run reproduced the cfg-excluded survivor and the copy_text timeout. The real no_std rlib compiled successfully.
