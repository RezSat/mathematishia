# MAT-NUM-1302 — Reverse-mode automatic differentiation on source-bound DAGs

v1 | specification_drafted | numerics | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0901, MAT-IO-1202. Owner assigns execution. Extended scope X-141.

## Mathematical contract and implementation algorithm
For typed scalar output DAG from checked evaluation IR, forward evaluate every node with exact rational or certified intervals, retain domain and differentiability obligations. Initialize adjoints all0, output1; reverse topological order, accumulate λ_parent += λ_node ∂node/∂parent, e.g. add 1, mul other operand, inverse −1/u² if u≠0, integer powers and reviewed elementary chain rules. Shared parents accumulate all edges including repeated operand; no overwrite. Return gradient ordered by input IDs, exact polynomial or enclosure, source undefined/differentiability status. Verify local derivative rules and reverse accumulation independently; compare forward AD small dimensions, directional derivative identity. For piecewise only active branch if strict branch guard proven; boundary differentiability separate. Cap nodes4096,inputs64, edges8192, cumulative work/storage. No higher-order reverse or arbitrary code differentiation.

## Derived acceptance keys and adversarial cases
f=(x+y)^2, x1,y2 grad(6,6), shared subexpression correct; f=x*x derivative2x not x; f=1/x at0 undefined; sqrt0 value defined derivative not admitted. Reject lost adjoint contribution.

## Public operation
numeric.reverse_ad (R|Q): source:E,variables:[S],point:Vec -> value,gradient,forward_and_reverse_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/reverse_ad.rs (proposed)
- crates/kernel/tests/reverse_ad_num_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
