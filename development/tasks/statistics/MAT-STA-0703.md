# MAT-STA-0703 — Exact weighted least squares and bounded polynomial regression

v1 | specification_drafted | statistics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0402, MAT-LIN-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Given rational x,y,w>=0, at least one positive weight, model y≈Σ_{j=0}^d β_j x^j, d<=4. Construct design X, W diagonal; exact normal eq X^TWX β=X^TWy, solve using checked rank/affine proof; ignore zero-weight rows in effective rank (record), verify residual weighted orthogonality and weighted SSE. Full-rank unique; deficient affine coeffs, fitted values at positive-weight design fixed, predictions outside not identified. R² only with intercept and weighted SST>0; no ordinary t inference unless weight interpretation/model specified (frequency vs inverse variance etc). Native exact rational, not f64 normal equations. n<=256, d<=4. Numerical fitting QR weighted sqrt W separate.

## Derived acceptance keys and adversarial tests
x=[0,1,2], y=[1,3,5], weights[1,2,1] line β=(1,2),SSE0; zero weight outlier ignored with record. x=[−1,0,1], y=[1,0,1], quadratic β=(0,0,1). all x same rank deficient; reject negative weight and fabricated p-value.

## Source and ownership
MAT-STA-0402 exact multiple LS and numerical QR task.
- crates/kernel/src/weighted_regression.rs (proposed path)
- crates/kernel/tests/weighted_regression_mat_sta_0703.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
