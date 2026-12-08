# MAT-STA-0801 — Exact rank correlation and finite permutation inference

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0305, MAT-STA-0101. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-019.

## Mathematical contract and implementation algorithm
Spearman correlation: sort rational observations, assign average ranks to ties exactly, Pearson correlation of rank vectors; undefined if constant ranks. Kendall tau-b: count concordant C, discordant D, ties only x T_x, ties only y T_y, ignore both ties, τ=(C−D)/sqrt((C+D+T_x)(C+D+T_y)), undefined zero denominator. O(n²), n≤1024. For exact randomization test of association under exchangeability, n≤8, enumerate all n! index permutations of y (ties repeated with multiplicity), compute chosen statistic exact (Spearman compare squared magnitude and sign to avoid sqrt), p= count(|stat_perm|≥|observed|)/n! for two-sided, or specified one-sided. Assumption exchangeability declared, no asymptotic normal approximations. Degenerate permutation statistics if zero rank reject. Cap40320 perms, cumulative work.

## Derived acceptance keys, adversarial and boundary cases
x=[1,2,3],y=[3,2,1] Spearman−1,Kendall−1; n3 no ties perfect correlation two-sided permutation p=2/6=1/3. x=[1,1,2] ranks1.5,1.5,3; constant vector undefined. Reject tie correction omitted, sampling instead of exhaustive mislabeled exact.

## Source and exclusive proposed ownership
Exact covariance and combinatorial kernels.
- crates/kernel/src/rank_permutation.rs (proposed path)
- crates/kernel/tests/rank_permutation_mat_sta_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
