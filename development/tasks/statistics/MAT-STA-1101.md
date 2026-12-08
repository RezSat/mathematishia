# MAT-STA-1101 — Exact multinomial contingency tests and certified chi-square approximation

v1 | specification_drafted | statistics | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0601, MAT-STA-0902. Owner assigns execution. Extended scope X-092.

## Mathematical contract and implementation algorithm
For nonnegative integer table r×c, remove all-zero rows/columns only with explicit structural policy and record; otherwise invalid expected0. Independence expected E_ij=row_i col_j/N, Pearson X²=Σ(O−E)²/E exact rational, df=(r−1)(c−1), p certified χ² survival only under declared iid/multinomial and asymptotic approximation; report expected cell sizes and caveat, no exact distribution assertion. For fixed-margin exact test enumerate all tables via recursive cell allocation satisfying remaining row/col totals; mass ∏ row!∏col!/(N!∏cells!), verify sum1. Two-sided probability ordering p=sum mass≤observed mass, tie exact, distinguish statistic-order test. Cap r,c≤4,N≤32 exact enumeration≤100000 and work; otherwise report statistic/approx tail or resource.

## Derived acceptance keys and adversarial cases
[[2,0],[0,2]] Pearson4,df1, exact p1/3; [[1,1],[1,1]] Pearson0,p1; zero margin handled explicitly. Reject unverified enumeration, asymptotic p labeled exact.

## Public operation
statistics.contingency_test (Q|R): table:[[Z]],method:pearson|fixed_margin_exact,model:S,width:Q -> statistic,df,p_value,method_and_assumptions. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/contingency_inference.rs (proposed)
- crates/kernel/tests/contingency_inference_sta_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
