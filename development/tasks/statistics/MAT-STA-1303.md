# MAT-STA-1303 — Exact finite categorical association and Cohen kappa

v1 | specification_drafted | statistics | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0701, MAT-STA-1101. Owner assigns execution. Extended scope X-151.

## Mathematical contract and implementation algorithm
For square confusion table nonnegative integers N>0, observed agreement p_o=Σ diagonal/N, expected chance p_e=Σ row_i col_i/N², κ=(p_o−p_e)/(1−p_e), undefined when p_e=1 (even perfect agreement). Weighted kappa with explicit disagreement weights W_ij≥0,W_ii=0: 1−observed_disagreement/expected_disagreement, require positive expected. For rectangular contingency table Cramér V=sqrt(X²/[N min(r−1,c−1)]) for dimensions≥2 and positive margins; exact symbolic root or certified enclosure. Sensitivity/specificity/precision for binary table with explicit label ordering, undefined zero denominators, no threshold inference. Cap r,c≤64, counts bit cap.

## Derived acceptance keys and adversarial cases
[[8,2],[1,9]] p_o17/20,p_e1/2,κ7/10; perfect one category p_e1 undefined. 2×2 [[2,0],[0,2]] V1. Reject row/column class swap and zero denominator default0.

## Public operation
statistics.categorical_association (Q|R): table:[[Z]],kind:kappa|weighted_kappa|cramers_v|binary_metrics,weights:Mat optional -> statistics,denominator_and_convention_evidence. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/categorical_association.rs (proposed)
- crates/kernel/tests/categorical_association_sta_1303.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
