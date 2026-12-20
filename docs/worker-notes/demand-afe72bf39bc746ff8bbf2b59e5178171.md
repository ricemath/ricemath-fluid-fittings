Task FFIT-WORKFLOW-ACTIONS-RUN-ON-NODE24: replace the ten supplied action pins in three workflows.
Preserve action inputs and the prerequisite test fixtures.
Check the exact replacements, run the existing Node tests, and run tools/gate.sh.
The required session notes are the only additional file beyond the workflow changes.
The baseline prerequisite suite passed 125 tests; the exact requested pins were absent. Replaced exactly ten pins; the inputs and fixture strings remain untouched. Next: focused verification and the full gate.
