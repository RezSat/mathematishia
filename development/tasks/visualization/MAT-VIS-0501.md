# MAT-VIS-0501 — Certified exact one-dimensional inequality region visualization

v1 | specification_drafted | visualization | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0201, MAT-SEM-0202. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Given verified finite real interval/singleton set and finite view window, intersect using set algebra; output ordered segments with exact algebraic endpoints, closure, arrows for unbounded outside window, excluded holes and singleton markers. Approximate endpoint positions only via certified intervals to requested viewport tolerance; if two distinct endpoints overlap pixel uncertainty, mark cluster not merge semantic sets. No UI. Cap64 components, endpoint enclosure budget; verify projection clipping vs true interval closure separately.

## Coordinator-derived public acceptance keys
x²≥1 ->(−∞,−1]∪[1,∞), arrows; x≠0 open hole; x=0 singleton; clipping [−10,10] view at −2 not true closed endpoint. Reject semantic merging due pixel tolerance.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/number_line.rs (proposed path)
- crates/kernel/tests/number_line_mat_vis_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-010: [exact rational inequality sign charts](../../research/06_EQUATION_SOLVING.md)
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
