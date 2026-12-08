# MAT-STA-1301 — Certified Welch inference with positive rational degrees of freedom

v1 | specification_drafted | statistics | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0602, MAT-TRN-0602, MAT-STA-0601. Owner assigns execution. Extended scope X-149.

## Mathematical contract and implementation algorithm
Extend central Student t tail to ν>0 rational within positive beta backend: x≥0 S=1/2 I_{ν/(ν+x²)}(ν/2,1/2), x<0 symmetry. Same substitution proof works positive real ν (density gamma normalization reviewed); no integer rounding. For Welch samples exact means/variances, SE² and Satterthwaite ν=(s1²/n1+s2²/n2)²/[(s1²/n1)²/(n1−1)+(s2²/n2)²/(n2−1)]. Require n_i≥2, positive SE, at least one positive variance (zero group variance model caveat); ν exact rational, backend parameter cap may refuse. t symbolic radical, interval monotone tail; quantile by bisection with rational ν. Report approximate Welch–Satterthwaite inference model, not exact finite-sample distribution when variances unequal. CI and p certified numerically for declared approximation, not statistical certainty.

## Derived acceptance keys and adversarial cases
s1²1,s2²4,n1=n2=3 ->ν50/17, never round3. Equal variances equal n gives integer df2n−2; mean difference0 t0,p1. Reject both variances0 or claiming exact model coverage.

## Public operation
statistics.welch_fractional_df (R): left:Vec,right:Vec,null:Q,alternative:S,alpha:Q,width:Q -> statistic,df:Q,p_enclosure,confidence_interval,model_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/welch_fractional_df.rs (proposed)
- crates/kernel/tests/welch_fractional_df_sta_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
