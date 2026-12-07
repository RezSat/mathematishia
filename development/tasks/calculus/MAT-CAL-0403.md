# MAT-CAL-0403 — Bounded elementary integration decision in simple exponential towers

v1 | research_required | calculus | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0310. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Restrict differential field Q(x)(t) with t=e^(ax), rational a≠0, t'=at. For integrand r(x)t with r∈Q[x], solve g'+a g=r descending polynomial coefficients; unique polynomial g. For rational r with poles, examine valuation at each finite pole: derivative raises pole order, possible g rational requires constrained denominator; derive degree/pole bounds and solve exact linear coefficients, verify equation. This is only rational-in-x coefficient ansatz, not full Risch nonelementarity unless Liouville theorem and extension assumptions independently reviewed. Deliver reviewed rational-solution criterion and separate no-solution vs unresolved status. Compare existing polynomial-times-exp integration before coding.

## Independently derived public keys and adversarial cases
r=x,a=2 gives g=x/2−1/4; r=1/x,a=1 no rational g by pole order argument (do not infer full nonelementary until theorem); r=−1/x²+1/x,a=1 g=1/x. Reject wrong constant field/extension assumptions.

## Source and ownership
existing polynomial_analytic.rs already handles polynomial case; only rational extension decision.
- development/architecture/MAT-CAL-0403.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-057: [logarithmic part by Rothstein–Trager (RT), LRT alternative](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
