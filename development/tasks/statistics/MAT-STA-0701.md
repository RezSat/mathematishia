# MAT-STA-0701 — Exact finite joint distributions, marginals and independence

v1 | specification_drafted | statistics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Finite joint PMF on ordered rational supports X,Y, matrix entries nonnegative exact total1. Marginal row/column sums, conditional P(X=x|Y=y)=p_xy/p_y if p_y>0; zero conditioning undefined. Independence iff all p_xy=p_x p_y exactly; covariance E[XY]−EX EY, correlation if both variances>0. Distribution of X+Y via exact map rational value→sum probabilities, no independence assumed. For convolution of independent inputs explicitly certify product joint, support cap. Extend law of total expectation E_X=Σ p_y E[X|Y=y] ignoring zero-mass terms without evaluating undefined conditionals. Caps support each<=64, cells<=4096, output support<=4096.

## Derived acceptance keys and adversarial tests
joint fair independent Bernoulli four masses1/4, cov0, X+Y masses1/4,1/2,1/4. joint diagonal masses1/2 cov1/4,r1; X uniform{-1,0,1},Y=X² covariance0 but dependent (counterexample). Reject negative masses and zero conditional.

## Source and ownership
Finite probability kernel and descriptive covariance tasks.
- crates/kernel/src/joint_probability.rs (proposed path)
- crates/kernel/tests/joint_probability_mat_sta_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
