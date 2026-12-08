# MAT-STA-0601 — Certified Student t, chi-square and F distribution tails

v1 | specification_drafted | statistics | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0602, MAT-NUM-0502. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Central distributions only, positive integer df≤16 (start due gamma cap, F denominator a+b cap check). Student t ν: for x>=0 survival=1/2 I_{ν/(ν+x²)}(ν/2,1/2); for x<0 survival=1−survival(-x), CDF symmetry, x0 exactly1/2. χ² ν: CDF P(ν/2,x/2), survival Q; x<0 CDF0. F(d1,d2) x>=0: CDF I_{d1 x/(d1 x+d2)}(d1/2,d2/2); survival use complementary beta argument d2/(d1 x+d2) and swapped parameters, x<0 CDF0. Verify transformation from normalized densities by substitution and monotonicity; independent theorem review. Quantiles use generic monotone inverse with domain-specific brackets expanded dyadically (positive support starts0, t two-sided), certified tail comparisons; p=0,1 extended endpoint convention explicit. x rational |x|<=128 or resource; no noncentral, arbitrary df or asymptotic approximate tails. Preserve tail-relative accuracy and statuses.

## Acceptance fixtures and failure tests

t1 CDF1=3/4 (Cauchy), t any CDF0=1/2; χ²2 survival2=e^-1; F(1,1) CDF1=1/2; F(2,2) CDF3=3/4. Quantile χ²2 p=1/2=2ln2; p0=0 positive support, p1∞. Reject wrong t factor 1/2, F swapped df, extreme tail rounded0 as exact.

## Source and ownership

Distribution kernel new; MAT-STA-0304 remains independent review gate.
- crates/kernel/src/student_chisq_f.rs (proposed path)
- crates/kernel/tests/student_chisq_f_mat_sta_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
