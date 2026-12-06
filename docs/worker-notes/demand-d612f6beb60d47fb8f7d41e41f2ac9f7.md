Will derive release verification criteria from PLAN.md, specs, provenance and filtered public signatures.
Will avoid implementation bodies, test sources, fixtures and oracle source during criteria authoring.
Will write docs/sverif/dod.md, then run the required project gate with local temporary/cache folders.
The session requires this notes file in addition to the task's requested document.
Read all 16 specs and filtered signatures; specs extend beyond the old scope table. No network attempted under the session prohibition.
A Go glob filter unexpectedly included test declaration lines and two one-line method bodies; no test body was inspected. Corrected subsequent filtering to exclude test paths before reading.
