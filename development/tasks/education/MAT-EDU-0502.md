# MAT-EDU-0502 — Checked derivative and integral teaching trace templates

v1 | specification_drafted | education | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0303, MAT-CAL-0306, MAT-EDU-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Typed derivative proof tree sum/product/chain/power on admitted domain; each node records source subexpression, child derivatives, rule guard and verified successor. Integrals substitution template records u,du and exact multiplier identity; parts records chosen u,dv and verified v,du plus boundary if definite; verify final primitive derivative independently on original connected domain. No derivative equality from prose. Explain stable rule labels and conditional steps, hints first applicable rule only. Cap128 nodes/64 steps, partial trace separate from result.

## Coordinator-derived public acceptance keys
d sin(x²)=2x cos(x²); ∫2x cos(x²)=sin(x²)+C; missing 2x rejected; ln x derivative only x>0; integration constant per component. Reject forged subexpression or unverified template.

## Source and exclusive proposed ownership
calculus_rule_checks.rs, step_records.rs and derivation_render.rs.
- crates/kernel/src/calculus_teaching.rs (proposed path)
- crates/kernel/tests/calculus_teaching_mat_edu_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
