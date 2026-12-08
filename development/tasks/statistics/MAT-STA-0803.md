# MAT-STA-0803 — Kaplan–Meier survival estimation with exact risk-set handling

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0301, MAT-STA-0504. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-021.

## Mathematical contract and implementation algorithm
Input right-censored nonnegative rational times and event boolean, no delayed entry initially. Sort distinct times; at t_j risk n_j=# with time≥t_j, deaths d_j, censor c_j. Convention events before censor at same time; product S_j=S_(j−1)(1−d_j/n_j), risk next subtract d+c. Exact step function right-continuous; median earliest t with S≤1/2, undefined/unreached if none. Greenwood variance S² Σ d/[n(n−d)] for d<n, if d=n terminal S0 and Greenwood formula singular, report explicit degenerate/unavailable (do not evaluate 0*∞); confidence interval requires separate reviewed transformation and asymptotic model, no fabricated interval. Restricted mean survival to supplied τ within supported followup: sum step intervals exact, censoring assumptions explicit. n≤4096, exact counts/rational bits.

## Derived acceptance keys, adversarial and boundary cases
times(1 event,2 censor,3 event): n3,d1 ->S2/3; t2 censor unchanged; t3 n1,d1 ->S0, median3, Greenwood terminal unavailable. At tied time 2 events one censor risk includes all before update. All censored S1 median unreached. Reject negative time or censor treated death.

## Source and exclusive proposed ownership
Applied actuarial/probability scope extension; statistical interpretation not medical advice.
- crates/kernel/src/survival_analysis.rs (proposed path)
- crates/kernel/tests/survival_analysis_mat_sta_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
