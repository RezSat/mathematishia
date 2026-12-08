# MAT-EDU-1301 — Checked probability and statistics worked-solution traces

v1 | specification_drafted | education | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-EDU-0901, MAT-STA-1101, MAT-STA-1204. Owner assigns execution. Extended scope X-156.

## Mathematical contract and implementation algorithm
Typed derivations for finite PMF normalization, expectation/variance, binomial/hypergeometric probabilities, conditional/Bayes, contingency Pearson statistic and confidence/test decision. Trace each datum/count, formula convention, exact intermediate, model declaration and numerical tail enclosure separate. For hypothesis tests steps null/alternative, statistic, df, model, p interval, decision only if comparison proven; no p(null true), no exact inference for approximate distribution. Check student errors by recomputation (wrong denominator n vs n−1, one/two-sided, conditional reversed) with witness. For variance exact E[X²]−E[X]², sample/pop formulas explicit. Cap64 steps, output proof references, trace partial.

## Derived acceptance keys and adversarial cases
Bernoulli p1/3 E1/3,var2/9; sample[1,2,3] mean2,s²1 vs population2/3; contingency [[2,0],[0,2]] Pearson4, exact fixed-margin p1/3 different method. Reject treating p=.03 as probability null true.

## Public operation
education.statistics_steps (structured): template:S,arguments:TypedObject,max_steps:N -> verified_result,checked_steps,model_and_trace_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/statistics_teaching.rs (proposed)
- crates/kernel/tests/statistics_teaching_edu_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
