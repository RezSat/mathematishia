# MAT-NUM-0502 — Certified monotone distribution and elementary quantile inversion

v1 | specification_drafted | numerics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-STA-0501. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Generic monotone function contract with certified strict monotonicity, continuous finite bracket [a,b], value enclosures at endpoints and exact target q. Require inequalities F(a)≤q≤F(b) certified, exact equality endpoint handled. Bisect; if interval contains q refine evaluator precision (bounded) or return unresolved bracket retaining existence. Use exact derivative lower bound m>0 to convert residual to x error if available; no assumption near tails. Inverse returns interval and certified width, not exact root. Infinite endpoints handled by domain-specific sentinel, not numeric search. 128 splits,16 refinements, shared budget.

## Coordinator-derived public acceptance keys
normal median q1/2 exact0 via symmetry; inverse exp target2 in[0,1]; q outside range invalid; flat F not unique under contract. Reject treating midpoint interval overlap as equality.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/monotone_inverse.rs (proposed path)
- crates/kernel/tests/monotone_inverse_mat_num_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-038: [root finding and certified uniqueness](../../research/17_NUMERICAL_METHODS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
