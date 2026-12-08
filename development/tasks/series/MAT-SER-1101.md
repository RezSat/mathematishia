# MAT-SER-1101 — Exact rational antidifference by pole-orbit decomposition

v1 | specification_drafted | series | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0401, MAT-ALG-0201, MAT-SER-0301. Owner assigns execution. Extended scope X-073.

## Mathematical contract and implementation algorithm
For R(k)∈Q(k) whose denominator completely splits into rational linear factors, partial fractions R=P+Σ c_(a,j)/(k−a)^j. Polynomial P has rational polynomial antidifference. Group poles a by fractional part mod Z and order j. For ΔG=G(k+1)−G(k), coefficient at pole a is g_(a+1,j)−g_(a,j). Necessary each orbit/order sum c=0 by finite support telescoping; sufficient choose g at min pole=0 then g_(a+1)=g_a+c_a across integer range to max, final0. Verify exact rational identity. Necessity for arbitrary rational G over C: poles outside these orbits cannot contribute nonzero finite chain without R poles; nonrational orbit cannot be canceled except zero, all orders independent, polynomial part separate. Cap poles≤16, orbit span≤128, order≤8, coefficient growth. For symbolic definite integer sum require original summand defined at all indices, verify telescoped endpoints and interior antidifference poles; if G has internal poles where Δ cancels, split/unsupported, not evaluate undefined intermediate. No hypergeometric generalization.

## Derived acceptance keys and adversarial cases
1/k−1/(k+1)=Δ(−1/k); 1/k no rational antidifference (orbit sum1). 1/(k−1/2)^2−1/(k+1/2)^2 telescopes. Reject orbit grouping by approximate fractional part or omitted pole.

## Public operation
series.rational_antidifference (Q): summand:RationalPoly -> antidifference_or_proved_none,orbit_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/rational_antidifference.rs (proposed)
- crates/kernel/tests/rational_antidifference_ser_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
