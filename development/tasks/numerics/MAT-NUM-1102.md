# MAT-NUM-1102 — Adaptive certified Gauss–Legendre panel quadrature

v1 | specification_drafted | numerics | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0804, MAT-NUM-0703, MAT-NUM-1101. Owner assigns execution. Extended scope X-087.

## Mathematical contract and implementation algorithm
On each rational interval panel choose Gauss order n=2 or4 with reviewed exact algebraic node/weight enclosures. Evaluate f at node intervals via domain-aware certified evaluator; account for node, weight and arithmetic uncertainty. If f∈C^{2n} on panel and derivative sup M certified, use Gaussian remainder constant from MAT-NUM-0804 scaled by halfwidth^(2n+1). Sum quadrature interval plus symmetric truncation error. Adapt split widest contribution; if derivative bound unsupported but f continuous with range enclosure fallback range panel; if singular/undefined report unresolved region, not ordinary integral. Final interval sum and partition proof, requested/achieved absolute and relative width. Cap panels4096,n4, derivative degree/expression cap, work. Compare range/Taylor existing on same corpus; no heuristic error-difference as certificate.

## Derived acceptance keys and adversarial cases
polynomial x³ on[0,1] n2 exact1/4 in algebraic enclosure; sin x on[0,π/2] requires rational endpoint or separately certified endpoint extension; |x| crossing0 fallback split. Reject unproved derivative or missing node uncertainty.

## Public operation
numeric.adaptive_gauss (R): source:E,variable:S,interval:Interval,order:N,width:Q -> integral_enclosure,panel_and_error_certificates. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/adaptive_gauss.rs (proposed)
- crates/kernel/tests/adaptive_gauss_num_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
