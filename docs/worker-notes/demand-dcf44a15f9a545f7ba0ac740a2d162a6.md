I will add caller-owned error detail checks to the C replay, thread, and smoke tests.
I will preserve the existing fixtures and implementation, except for the required temporary mutation check.
I will run focused tests, restore the temporary mutation, and run the declared gate.
The launcher handles commits; this record will capture verification and any differences.
