# MAT-API-0501 — Operation-specific exact scalar public route acceptance

v1 | specification_drafted | interfaces | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-API-0301, MAT-ARI-0301, MAT-ARI-0201, MAT-ARI-0202, MAT-NTH-0202. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
First concrete parity slice: versioned typed operations div_rem_euclidean, integer_gcd_bezout, modular_inverse/power, rational radix parse/render, percent_of/change. Specify exact decimal string integer/rational inputs (no f64), integer radix/base field, status and certificate payload; validate size before decode, route to native kernels, CLI JSON and Python typed wrapper, preserve existing polynomial gcd command distinct. Each operation independently advertised only after dependency integrated. Test canonical results and malformed/undefined/resource in Rust, CLI and installed Python; cap≤24 fixtures. No production Python arithmetic.

## Coordinator-derived public acceptance keys
−13 divrem5=(−3,2); inverse3 mod11=4; 0.(3)=1/3; percent15 of80=12; divide0 invalid/undefined per contract; p=0 modulus invalid. Compare exact typed results, not text.

## Source and exclusive proposed ownership
CLI/PARITY.md, Python README, frontend problem.rs; new specific route ownership.
- crates/frontend/src/problem.rs (existing path at pinned tree)
- crates/kernel/src/problem_result/wire.rs (existing path at pinned tree)
- crates/cli/src/lib.rs (existing path at pinned tree)
- crates/python/src/lib.rs (existing path at pinned tree)
- crates/cli/tests/exact_scalar_routes.rs (proposed path)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
