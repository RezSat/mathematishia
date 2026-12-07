# MAT-CAL-0503 — Improper power and exponential integral convergence

v1 | specification_drafted | calculus | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301, MAT-TRN-0402. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
On [0,b] with b>0 rational, integrand x^p, p rational: converges iff p>−1 with b^(p+1)/(p+1), principal real positive; p=−1 log divergent, p<−1 power divergent. On [a,∞),a>0, converges iff p<−1 with −a^(p+1)/(p+1). For e^-λx on [0,∞) λ>0 integral1/λ; x^n e^-λx n integer≤16 via Gamma n! / λ^(n+1), proof boundary t^n exp decay. Return exact symbolic powers if not rational, domain and convergence proof separate. No general improper product or comparison test claim.

## Coordinator-derived public acceptance keys
∫0^1 x^-1/2=2; ∫0^1 1/x diverges; ∫1∞ x^-2=1; ∫0∞ x²e^-2x=1/4; λ=0 divergent constant. Reject equality threshold and cancellation across singularity.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/improper_templates.rs (proposed path)
- crates/kernel/tests/improper_templates_mat_cal_0503.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
