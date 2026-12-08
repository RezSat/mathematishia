# MAT-SER-1102 — Bernoulli numbers and exact Euler–Maclaurin summation

v1 | specification_drafted | series | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0301, MAT-CAL-0303, MAT-NUM-0703. Owner assigns execution. Extended scope X-074.

## Mathematical contract and implementation algorithm
Compute Bernoulli B0=1, B_n=−(1/(n+1))Σ_{j=0}^{n−1} C(n+1,j)B_j, B1=−1/2. Bernoulli polynomial B_n(t)=Σ C(n,j)B_j t^(n−j); verify derivative and B_n(1)−B_n(0)=0 for n≠1, =1 for n1. For integer a≤b and C^{2p} f on [a,b], inclusive sum =∫_a^b f+(f(a)+f(b))/2+Σ_{r=1}^p B_{2r}/(2r)! [f^{(2r−1)}(b)−f^{(2r−1)}(a)] + R; |R|≤(b−a) M sup_{[0,1]}|B_{2p}(t)|/(2p)! with M bound |f^{(2p)}|. Derive via periodic Bernoulli integration by parts; review theorem including a=b special direct. For polynomial degree<2p remainder0; for degree=2p can exact integrate periodic Bernoulli mean0 but do not assume. Sup via coefficient L1 or Bernstein. Use certified quadrature/derivative interval, output exact or enclosure. p≤8, interval length≤10^6, derivative term cap. No asymptotic divergent series treated convergent.

## Derived acceptance keys and adversarial cases
B2=1/6,B4=−1/30; sum k²1..3=14 with p2 exact; constant f sum b−a+1; a=b f(a). Reject B1 sign, missing endpoints, unproven derivative bound.

## Public operation
series.euler_maclaurin (R): source:E,variable:S,lower:Z,upper:Z,order:N,width:Q -> exact_or_enclosure,derivative_and_remainder_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/euler_maclaurin.rs (proposed)
- crates/kernel/tests/euler_maclaurin_ser_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
