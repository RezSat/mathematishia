# MAT-STA-0902 — Multinomial and Dirichlet-multinomial exact probability

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0101, MAT-STA-0701, MAT-STA-0802. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-040.

## Mathematical contract and implementation algorithm
Multinomial n integer≥0, p_i rational≥0,sum1, counts k_i≥0 sum n. PMF n!/∏k_i! ∏p_i^k_i, define 0^0=1 for absent category count only, if p0,k>0 mass0. Means n p_i, covariance diag n p_i(1−p_i), offdiag−n p_i p_j; verify generating function (Σp_i z_i)^n and normalization by multinomial theorem. Dirichlet prior α_i>0 rational, posterior α_i+k_i, predictive Dirichlet-multinomial m draws mass m!/∏j_i! ∏(α_i)_(j_i)/(Σα)_m, exact rising factorial; mean proportion α_i/Σα. No arbitrary multivariate continuous density evaluator until reviewed. k≤16 categories,n≤512, enumeration only combinations≤4096, exact bits.

## Derived acceptance keys and adversarial tests
n2,p=(1/2,1/2), counts(1,1) mass1/2, covariance−1/2. Dirichlet(1,1) predictive m2 counts(0,2),(1,1),(2,0) each1/3; matches beta-binomial. Reject counts total mismatch, negative p, all zero α.

## Source and proposed exclusive ownership
Finite probability and conjugate Bayes tasks.
- crates/kernel/src/multinomial.rs (proposed path)
- crates/kernel/tests/multinomial_mat_sta_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
