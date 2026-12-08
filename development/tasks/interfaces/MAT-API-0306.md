# MAT-API-0306 — Advanced, applied, numerical, teaching and plot parity

v1 | specification_drafted | interfaces | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-API-0301, MAT-ADV-0301, MAT-ADV-0302, MAT-APP-0301, MAT-NUM-0302, MAT-EDU-0301, MAT-VIS-0302. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Graph/group certificates, unit dimensions, timing, precision, teaching versus answer status and uncertainty cells. Keys nonfield ring, unit mismatch, unmet precision, partial teaching, unknown plot cell. Maintain operation-to-kernel-task matrix; advertise only individually integrated/reviewed operations. First bounded integrated family, then split route changes by actual operation dependencies; no monolithic rewrite. Shared typed fixture, Rust/CLI JSON/Python installed wheel semantic parity; preserve legacy routes and documented representations. Cap64 fixtures per increment.

## Independently derived public keys
All stated keys yield same typed semantics through three routes. Missing route not parity; malformed and resource refusal remain distinct. No Python math.

## Source and proposed ownership
CLI/PARITY.md and Python README; exact route audit required.
- crates/frontend/src/problem.rs (existing at pinned tree)
- crates/kernel/src/problem_result/wire.rs (existing at pinned tree)
- crates/cli/src/lib.rs (existing at pinned tree)
- crates/python/src/lib.rs (existing at pinned tree)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)
- crates/cli/tests/mat_api_0306.rs (proposed path)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
