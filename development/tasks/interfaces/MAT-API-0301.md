# MAT-API-0301 — Shared native operation registry and versioned transport

v1 | specification_drafted | interfaces | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201, MAT-IO-0303. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Audit current ProblemOperation/Request/Result and v1/v2. Stable operation name, typed request, domain/precision/limits, versioned result and error categories. Rust authority, CLI/Python same adapter, exact values as strings/Fraction per compatibility. Version negotiation, unknown op/version refusal, deterministic statuses, no silent migration. One representative operation proves pattern; cap bytes/depth. Preserve legacy fixture.

## Independently derived public keys
Exact1/3 same all three, divide0 distinct unsupported, partial not empty, old v1 unchanged, wrong version rejected.

## Source and proposed ownership
kernel problem_result.rs/wire, frontend problem.rs, CLI/Python lib.rs.
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/kernel/src/problem_result.rs (existing at pinned tree)
- crates/frontend/src/problem.rs (existing at pinned tree)
- crates/cli/src/lib.rs (existing at pinned tree)
- crates/python/src/lib.rs (existing at pinned tree)
- crates/kernel/tests/operation_registry.rs (proposed path)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
