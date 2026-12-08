# MAT-STA-1204 — Exact multiple-testing adjustment and model-qualified decisions

v1 | specification_drafted | statistics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0403, MAT-STA-0602. Owner assigns execution. Extended scope X-123.

## Mathematical contract and implementation algorithm
Input exact rational p-values or certified intervals [l,u]⊂[0,1], m≤4096. Bonferroni adjusted min(1,m p_i). Holm sort ascending exact p, adjusted p_(i)=min(1,max_{j≤i}(m−j+1)p_(j)), map back stable indices; BH adjusted min(1,min_{j≥i} m p_(j)/j), monotone. For interval p use conservative coordinatewise monotonicity: compute adjustments on all lower and all upper vectors, enclose each indexed result (prove monotone including ordering/ties). Reject/accept decision only if enclosure wholly ≤α or >α, else uncertain. Holm strong FWER under valid marginal p without dependence assumptions; BH FDR under independence/appropriate positive dependence, explicitly state model, no guaranteed control under arbitrary dependence (BY optional harmonic correction). Verify ranking, monotonic adjusted order, clamps.

## Derived acceptance keys and adversarial cases
p=(.01,.04,.03), Holm adjusted(.03,.06,.06), BH(.03,.04,.04); Bonferroni(.03,.12,.09). Ties stable same adjustment. Reject invalid p or exact decision on straddling interval.

## Public operation
statistics.adjust_pvalues (Q|R): p_values:[Q_or_Interval],method:bonferroni|holm|bh,alpha:Q,model:S -> adjusted_values,decisions,assumptions. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/multiple_testing.rs (proposed)
- crates/kernel/tests/multiple_testing_sta_1204.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
