Implement the optional Go cgo package over the existing C ABI within the assigned paths.
Read the repository plan and API contracts, then write fixture agreement and concurrency tests first.
Use compact wrappers with per-call error records; preserve pure Go behavior and no-cgo builds.
Run focused tests, benchmarks, and the declared gate; record results and limitations here.
Read the C header, ownership/error contract, pure Go API and fixture replay; wrote float fixture and concurrency tests before wrappers. Implementing the actual header coverage (24 float functions in two precisions plus exact adapters).
