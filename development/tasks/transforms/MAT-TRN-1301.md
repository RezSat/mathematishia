# MAT-TRN-1301 — Accelerated certified Hurwitz zeta via Euler–Maclaurin

v1 | specification_drafted | transforms | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-1104, MAT-SER-1102, MAT-NUM-0501. Owner assigns execution. Extended scope X-138.

## Mathematical contract and implementation algorithm
For real rational s>1,a>0, sum n=0..N−1 plus tail from x=N. Euler–Maclaurin: tail=(N+a)^(1−s)/(s−1)+(N+a)^−s/2+Σ_{r=1}^p B_{2r}/(2r)! (s)_(2r−1)(N+a)^(-s−2r+1)+R. Bound |R|≤sup|B_{2p}(t)|/(2p)! * (s)_(2p) (N+a)^(1−s−2p)/(s+2p−1) from integral of derivative magnitude. Verify all powers using certified log/exp, Bernoulli bound coefficient L1/Bernstein, rising factorial exact. Choose N,p via finite search, compare direct series enclosure; p≤8,N≤512, no arbitrary asymptotic optimum claim. For real 0<s<1, same formula analytic continuation only after reviewed theorem; do not use divergent sum derivation outside s>1. Complex extension use abs rising factorial and Re s bound separately future.

## Derived acceptance keys and adversarial cases
s2,a1 agrees ζ2; p1,N10 tail formula with positive B2 correction, rigorous remainder. Reject s1 pole and treating truncated asymptotic series exact.

## Public operation
special.hurwitz_zeta_accelerated (R): s:Q,a:Q,width:Q,order:N optional -> enclosure,euler_maclaurin_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/zeta_euler_maclaurin.rs (proposed)
- crates/kernel/tests/zeta_euler_maclaurin_trn_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
