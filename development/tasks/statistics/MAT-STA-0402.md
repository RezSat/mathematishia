# MAT-STA-0402 — Exact multiple least squares and model-qualified regression diagnostics

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-STA-0305. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For exact Q design X n×p, n≥p, response y; solve normal equations X^TX β=X^Ty exactly (not numerical algorithm). Verify residual orthogonal to columns and rank; full rank unique, deficient affine coefficient family with same fitted values, report nonidentifiability. SSE exact, R²=1−SSE/SST only if intercept present and SST>0, residual df n−rank. No p-values without declared iid normal model and verified distribution tails. n≤256,p≤16, exact context; numerical route Householder QR separately.

## Independently derived public keys and adversarial cases
X rows(1,0),(1,1),(1,2),y(1,2,2) β=(7/6,1/2),SSE1/6; duplicate columns nonunique but same fit; constant y undefined R² denominator. Reject using numerical normal equations as stable solver.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/multiple_regression.rs (proposed path)
- crates/kernel/tests/multiple_regression_mat_sta_0402.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
