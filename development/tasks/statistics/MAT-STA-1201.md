# MAT-STA-1201 — Exact multivariate normal model moments and conditional distributions

v1 | specification_drafted | statistics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0502, MAT-LIN-0301, MAT-STA-0303. Owner assigns execution. Extended scope X-120.

## Mathematical contract and implementation algorithm
Input rational mean μ and symmetric covariance Σ PSD; full density requires SPD verified LDL, singular distribution allowed only as degenerate affine law with rank and support, no Lebesgue density. Affine transform Y=A X+b mean Aμ+b,cov AΣA^T. Conditional partition X1|X2=x2 with Σ22 SPD: μ1+Σ12Σ22^-1(x2−μ2), covariance Σ11−Σ12Σ22^-1Σ21, verify PSD and block identities. Density for SPD x: exp(−(x−μ)^TΣ^-1(x−μ)/2)/sqrt((2π)^n detΣ), certified exp/pi/sqrt. No general multivariate CDF integration or iid inference. Dimension≤8, exact solve caps. Model declaration explicit.

## Derived acceptance keys and adversarial cases
μ0,Σ=[[1,1/2],[1/2,1]], X1|X2=2 ->mean1,var3/4. Independent diagonal unchanged. Σ all ones rank1 no full density. Reject nonPSD or conditioning inverse singular.

## Public operation
distribution.multivariate_normal (R): mean:Vec,covariance:Mat,query:affine|conditional|density,parameters:TypedObject,width:Q -> moments_or_density_enclosure,model_and_rank_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/multivariate_normal.rs (proposed)
- crates/kernel/tests/multivariate_normal_sta_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
