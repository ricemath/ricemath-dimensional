Implement the Excel metadata generator, manifest, runtime registration, and build within the named Excel paths.
Read the plan and existing Excel interfaces first; write Node regression tests before implementation.
Validate generated metadata and manifest, then run the full project gate without changing its configuration.
Keep generated fixtures and unrelated project files untouched; record verification and any constraints here.
The gate already invokes the requested commands; regression tests now fail because the generator, manifest and registration are absent. Network restrictions prevent consulting external Microsoft documentation; preserve provenance and use local interfaces.
