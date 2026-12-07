# MAT-API-0502 — Operation-specific real root and set result parity

v1 | specification_drafted | interfaces | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-API-0301, MAT-SOL-0301, MAT-SOL-0302, MAT-SOL-0401, MAT-SEM-0202. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Shared typed real solution response tagged finite/interval union/all/empty/partial, endpoint rational or selected-root witness with defining polynomial and isolating proof, infinity sentinels open, guard provenance and complete status explicit. Expose bounded rational, principal radical and absolute polynomial solves plus exact set union/intersection only when each native task integrated. Legacy quadratic wire unchanged; new schema version negotiation. Verify roundtrip independent endpoint order and source binding, no f64 root or text parsing. Cap root≤32/interval≤64/output bytes cap. CLI and installed Python same semantic representation.

## Coordinator-derived public acceptance keys
(x²−2)/(x−1)=0 exact ±sqrt2, sqrt(x+2)=x only2, |x²−1|=1 roots0,±sqrt2; 0/x=0 hole; x²+1 empty R; cap partial not empty. Reject closed infinity or wrong schema.

## Source and exclusive proposed ownership
problem_result/wire.rs and solution.rs, CLI/Python routes.
- crates/kernel/src/problem_result/wire.rs (existing path at pinned tree)
- crates/frontend/src/problem.rs (existing path at pinned tree)
- crates/cli/src/lib.rs (existing path at pinned tree)
- crates/python/src/lib.rs (existing path at pinned tree)
- crates/cli/tests/real_set_routes.rs (proposed path)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
