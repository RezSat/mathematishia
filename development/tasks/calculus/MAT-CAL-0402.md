# MAT-CAL-0402 — Verified real linear-over-quadratic primitive recurrence

v1 | specification_drafted | calculus | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0401, MAT-TRI-0401. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For monic q=x²+bx+c with Δ=4c−b²>0, split ax+d=(a/2)q'+(d−ab/2). Complete square q=u²+h², u=x+b/2,h=sqrtΔ/2>0. ∫du/q=atan(u/h)/h. For k≥2, J_k=u/[2(k−1)h²(u²+h²)^(k−1)] +(2k−3)/[2(k−1)h²]J_(k−1), derivative identity; q' term q^(1−k)/(1−k) or log q for k1. Verify derivative and real domains, arbitrary constants per source component; coefficient algebra exact, k≤8. No reducible or nonmonic without normalization.

## Independently derived public keys and adversarial cases
∫1/(x²+1)=atan x; ∫1/(x²+1)^2=x/(2(x²+1))+atan x/2; ∫2x/(x²+1)=ln(x²+1); reject Δ≤0 or factor2 error.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/quadratic_integrals.rs (proposed path)
- crates/kernel/tests/quadratic_integrals_mat_cal_0402.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-057: [logarithmic part by Rothstein–Trager (RT), LRT alternative](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
