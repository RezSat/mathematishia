# MAT-STA-1203 — Exact empirical distribution and Kolmogorov–Smirnov finite-sample reference

v1 | specification_drafted | statistics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0504, MAT-DIS-0301. Owner assigns execution. Extended scope X-122.

## Mathematical contract and implementation algorithm
Sorted rational sample ECDF right-continuous F_n(x)=#≤x/n. For two samples compute D=max over pooled unique values |F_n−G_m| with tie groups updated together; exact rational. Exact two-sample permutation p under exchangeability: enumerate choose(n+m,n) label assignments of indexed pooled values (ties distinct), compute statistic, count D_perm≥D_obs; cap assignments≤100000, n+m≤20. Alternative no-ties dynamic lattice path count (i,j) allowed if |i/n−j/m|<D_obs, recurrence paths from left/up; p=1−count_strict/choose; valid continuous no-ties null only. One-sample known continuous CDF statistic interval using both left/right ECDF jumps; parameter fitting invalidates ordinary null calibration, p separate research. No asymptotic p exact claim.

## Derived acceptance keys and adversarial cases
samples[0,1],[2,3] D1, two-sided exact p2/6=1/3; identical samples D0,p1; tied samples evaluate pooled jumps. Reject no-ties DP used with ties or <= threshold wrong tail.

## Public operation
statistics.ks_two_sample (Q): left:Vec,right:Vec,method:permutation|no_ties_dp,model:S -> statistic,p_value_or_unresolved,enumeration_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/empirical_ks.rs (proposed)
- crates/kernel/tests/empirical_ks_sta_1203.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
