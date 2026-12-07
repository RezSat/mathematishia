# MAT-STA-0501 — Certified standard normal CDF and survival on bounded arguments

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0304, MAT-NUM-0201, MAT-NUM-0301, MAT-NUM-0102. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For rational |z|≤4, Φ(z)=1/2+(1/sqrt(2π))∫0^z e^-t²/2 dt. Exact rational series integrate Σ (-1)^k t^(2k)/(2^k k!), term z^(2k+1)/(2^k k!(2k+1)); for |z|≤4 ratio eventually <1 (k≥8 sufficient), bound tail by next term once monotonic; initial finite terms can grow, exact rational avoids cancellation. Enclose sqrt(2π) via pi/sqrt interval, divide outward; use symmetry for z<0, clamp [0,1]. For z>4 tail bound φ(z)/z and lower Mills bound z φ(z)/(z²+1) only after proof review; first slice outside unsupported. Survival direct 1−Φ with interval width refinement; relative extreme-tail precision separate. N≤256, work/bit cap, width verified. Quantile bisection only with certified comparisons, q exact.

## Coordinator-derived public acceptance keys
Φ0=1/2; Φ(−1)=1−Φ1, 0.8413<Φ1<0.8414 verified by series; z=4 survival positive enclosure if tight enough. Reject forged tail when terms not decreasing, exact decimal claim, z outside slice.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/normal_cdf.rs (proposed path)
- crates/kernel/tests/normal_cdf_mat_sta_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
