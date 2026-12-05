I will add tests that distinguish the surviving C call helper mutation.
I will inspect the copy_text timeout mutation and document its loop bound.
I will keep production code unchanged and validate focused tests, mutation probes, and the project gate.
The survivor is excluded by the default std feature; the exact replacement lacks T: Default when enabled. Added exported conversion boundary regressions and started the full mutation scan with two jobs per repository CPU limit.
