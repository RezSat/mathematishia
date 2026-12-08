# MAT-OPT-0501 — Bounded exact integer linear optimization by branch and bound

v1 | specification_drafted | optimization | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0301, MAT-OPT-0401. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Compact rational polytope explicit integer box bounds, dimension≤4, integer subset/all variables declared. At each node solve exact LP relaxation by prior certified bounded vertex method; infeasible prune; bound≤incumbent prune for maximization (ties not required if only one optimizer). If integral solution update incumbent; else choose first fractional integer variable, split x_i≤floor and ≥ceil. Verify child partition covers all integer feasible points, relaxation optimal certificate and prune reason. Finite box ensures termination, cap nodes1024; budget returns incumbent feasible lower bound and best unresolved upper bound (not optimal claim). No MILP generality.

## Coordinator-derived public acceptance keys
max x+y with x+y≤5/2,0≤x,y≤2 integers optimum2; contradictory integer bound x=.5 no feasible integer; reject pruning by approximate bound or missing branch.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/integer_lp.rs (proposed path)
- crates/kernel/tests/integer_lp_mat_opt_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-036: [linear programming contract](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
