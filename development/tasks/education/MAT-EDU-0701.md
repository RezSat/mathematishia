# MAT-EDU-0701 — Verified inequality sign-chart and interval teaching steps

v1 | specification_drafted | education | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0201, MAT-SEM-0202, MAT-EDU-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For rational univariate inequality with complete critical root/sign cell certificate, project into typed teaching steps: source domain exclusions, numerator/denominator factored or selected root witnesses, ordered critical points, one sample per open cell and exact sign, boundary truth including excluded poles, union of satisfying intervals. Each step references actual verified certificate, not independently guessed factorization. If algebraic endpoint rendered approximately, keep exact selected-root identity and display approximation separate. For student step multiplying inequality by expression, distinguish proven positive, proven negative (reverse), zero or unknown (case split), never unguarded multiply. Check omitted cell/endpoint and open/closed differences by exact set comparison. Cap64 cells,128 trace steps, trace partial separate from complete result.

## Derived acceptance keys and adversarial tests
(x−1)/(x+1)>0 ->(-∞,−1)∪(1,∞); ≥0 includes1 not−1. x²−2≤0 ->[-sqrt2,sqrt2]. Multiplying x>1 by −2 gives −2x<−2, no direction error. Reject cancellation of denominator or lost open cell.

## Source and ownership
Existing proof graph/step records and Boolean sign solver.
- crates/kernel/src/inequality_teaching.rs (proposed path)
- crates/kernel/tests/inequality_teaching_mat_edu_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-010: [exact rational inequality sign charts](../../research/06_EQUATION_SOLVING.md)
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
