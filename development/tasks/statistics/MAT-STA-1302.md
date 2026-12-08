# MAT-STA-1302 — Exact rank-based two-sample and paired permutation tests

v1 | specification_drafted | statistics | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0801, MAT-STA-1203. Owner assigns execution. Extended scope X-150.

## Mathematical contract and implementation algorithm
Mann–Whitney: pooled average ranks, U1=rank_sum1−n1(n1+1)/2, U2=n1n2−U1. Exact permutation p under exchangeability using indexed pooled assignments, statistic distance |U−n1n2/2| for two-sided, tie exact; cap assignments100000. Wilcoxon signed rank: paired differences, drop zeros only explicit Wilcox convention, ranks absolute differences average ties, W+=sum positive ranks, null sign symmetry; enumerate all 2^m sign vectors (m≤16), two-sided distance from total ranks/2. Report model null and alternative, no generic median test claim absent symmetry. Degenerate all zero differences status no nonzero evidence, p1 only defined policy. Use DP subset sums for half-integer ranks optional exact after scaling2.

## Derived acceptance keys and adversarial cases
two samples[1,2],[3,4] U1=0,two-sided p1/3; paired diffs(1,2,3) W+=6, two-sided p2/8=1/4; ties average rank. Reject ignoring ties/zeros or unpaired signed rank.

## Public operation
statistics.rank_test_exact (Q): kind:mann_whitney|wilcoxon_signed_rank,left:Vec,right:Vec,alternative:S,model:S -> statistic,p_value,enumeration_and_tie_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/rank_tests.rs (proposed)
- crates/kernel/tests/rank_tests_sta_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
