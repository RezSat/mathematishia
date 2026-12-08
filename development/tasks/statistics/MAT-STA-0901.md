# MAT-STA-0901 — Certified gamma, beta, Weibull and lognormal distributions

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0602, MAT-STA-0501, MAT-NUM-0502. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-039.

## Mathematical contract and implementation algorithm
Gamma shape a>0, rate λ>0: CDF P(a,λx) x≥0, survival Q, mean a/λ,var a/λ², density λ^a x^(a−1)e^-λx/Γ(a) for x>0, endpoint may diverge for a<1. Beta a,b>0 support[0,1], CDF I_x(a,b), mean a/(a+b),var ab/[(a+b)²(a+b+1)], endpoint density singular convention. Weibull shape k>0,scale s>0: S(x)=exp(−(x/s)^k), quantile s[−ln(1−p)]^(1/k), moments s^r Γ(1+r/k); lognormal μ∈Q,σ>0: CDF Φ((ln x−μ)/σ) for x>0, mean exp(μ+σ²/2),var exp(2μ+σ²)(expσ²−1), quantile exp(μ+σΦ^-1(p)). Use certified positive powers, log/exp and incomplete functions; interval input to CDF via monotonic endpoints; x≤0 support endpoints correct. Tail and quantile endpoint infinity explicit, density exact symbolic or enclosure. Admit params rational within backend caps, no numerical value if precision not attained; no noncentral.

## Derived acceptance keys and adversarial tests
Gamma(1,λ) equals Exp λ; Beta(1,1) uniform; Weibull k1 scale2 same Exp rate1/2; Lognormal μ0,σ1 median1. Gamma x0 density ∞ if a<1, not finite0. Reject rate/scale confusion, invalid params, unsupported tail treated0.

## Source and proposed exclusive ownership
Existing positive gamma/incomplete and normal CDF drafts.
- crates/kernel/src/continuous_families.rs (proposed path)
- crates/kernel/tests/continuous_families_mat_sta_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
