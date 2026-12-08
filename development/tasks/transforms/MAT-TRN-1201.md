# MAT-TRN-1201 — Exact convolution of causal polynomial-exponential functions

v1 | specification_drafted | transforms | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0101, MAT-CAL-0803. Owner assigns execution. Extended scope X-112.

## Mathematical contract and implementation algorithm
Admit f(t)=P(t)e^{a t}H(t),g(t)=Q(t)e^{b t}H(t), rational polynomials degree≤6, rates rational. For t≥0 convolution ∫0^t P(u)Q(t−u)e^{a u+b(t−u)}du. Expand product in Q[t,u], factor e^{bt}; if a=b integrate polynomial in u termwise. Else integrate u-polynomial times e^{(a−b)u} by descending recurrence, evaluate u=t and0, obtain sum of exp-poly at rates a,b. Verify symbolic differentiation/integration with parameter t, zero t0, independent Laplace transform product and sufficient ROC Re s>max(a,b). t<0 zero support, boundary convention at0 convolution0. Cap total degree12, expression terms128; no distributions or arbitrary convolution.

## Derived acceptance keys and adversarial cases
e^{at}*e^{at}=t e^{at}H(t); e^{at}*e^{bt}=(e^{at}−e^{bt})/(a−b)H(t) a≠b; 1* t=t²/2. Reject missing support or a=b division0.

## Public operation
transform.convolve_exp_poly (R): left:{poly:Poly,rate:Q},right:same -> causal_expression,transform_identity,ROC. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/laplace_convolution.rs (proposed)
- crates/kernel/tests/laplace_convolution_trn_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
