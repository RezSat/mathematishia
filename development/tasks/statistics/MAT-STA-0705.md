# MAT-STA-0705 — Exact bootstrap resampling and reproducible Monte Carlo semantics

v1 | specification_drafted | statistics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0103, MAT-STA-0504. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Typed resampling plan seed, PRNG algorithm/version, uniform integer index via rejection sampling (avoid modulo bias), sample size n, replicates B. Bootstrap iid empirical distribution only, each draw with replacement, statistic exact mean/median or supported regression coefficient. Return replicate list or exact sorted quantiles with method, percentile interval explicitly bootstrap approximation, not guaranteed finite-sample confidence. For tiny n<=5 enumerate all n^n ordered samples exactly with equal rational mass as independent reference; compare exact mean distribution moments, Monte Carlo empirical not exact. Random seed deterministic; no crypto security. Cap n<=256,B<=4096,total draws<=1e6, bounded rejection attempts; invalid empty, undefined statistic count explicitly, no silent dropping. Document model assumption and resampling uncertainty.

## Derived acceptance keys and adversarial tests
data[0,2], n2 exact bootstrap mean distribution0:1/4,1:1/2,2:1/4, mean1,var1/2. constant data every replicate constant; same seed/version same ordered draws. Reject bootstrap without replacement mislabeled or empirical quantile asserted exact population CI.

## Source and ownership
Descriptive stats and practice generator seed policy may be reused; distinct statistical semantics.
- crates/kernel/src/resampling.rs (proposed path)
- crates/kernel/tests/resampling_mat_sta_0705.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
