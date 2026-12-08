# MAT-STA-0802 — Exact conjugate Bayesian beta-binomial posterior and prediction

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0602, MAT-STA-0301. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-020.

## Mathematical contract and implementation algorithm
Bernoulli trials iid given p, prior Beta(a,b), a,b positive rational, observed k successes out of n, 0≤k≤n. Posterior Beta(a+k,b+n−k), mean A/(A+B), variance AB/[(A+B)²(A+B+1)]. Predictive for m future successes j: C(m,j) B(A+j,B+m−j)/B(A,B), compute exact rational rising-factorial ratio (A)_j(B)_(m−j)/(A+B)_m, verify sum1 by identity or exact sum. Credible interval equal-tail quantiles via certified beta CDF inversion; if params exceed backend cap return posterior exact and interval unsupported. Clearly Bayesian credible interval distinct frequentist CI; prior/model explicit. m,n≤512, exact bits/work. No general MCMC or inferred prior.

## Derived acceptance keys, adversarial and boundary cases
Beta(1,1), k3/n4 ->Beta(4,2), mean2/3,var2/63? AB=8/(36*7)=2/63. Predictive next success2/3; for m2 P(j2)=4*5/(6*7)=10/21. Reject prior0, k>n, interpreting posterior mass as frequentist coverage.

## Source and exclusive proposed ownership
Incomplete beta and finite probability kernels.
- crates/kernel/src/bayes_conjugate.rs (proposed path)
- crates/kernel/tests/bayes_conjugate_mat_sta_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
