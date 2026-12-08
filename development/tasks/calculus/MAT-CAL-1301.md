# MAT-CAL-1301 — Exact quadratic-radical primitives with real component certificates

v1 | specification_drafted | calculus | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0308, MAT-TRI-0601, MAT-SEM-1201. Owner assigns execution. Extended scope X-134.

## Mathematical contract and implementation algorithm
For rational a>0, q=a²−x², x²+a², or x²−a², derive and verify base primitives on open components q>0. For q=a²−x²: ∫dx/√q=asin(x/a), ∫√q dx=(x√q+a² asin(x/a))/2. For q=x²+a²: J=ln(x+√q) (argument positive), ∫dx/√q=J, ∫√q=(x√q+a² J)/2. For q=x²−a²: J=ln|x+√q| (nonzero on outer components), derivative1/√q for x>a and x<−a (check derivative: (1+x/√q)/(x+√q)=1/√q); ∫√q=(x√q−a² J)/2. Affine argument u=bx+c,b≠0 multiply 1/b, preserve components. ∫x/√q=±√q sign q derivative, ∫x√q=±q^(3/2)/3, exact polynomial-radical recurrence optional only reviewed. Verify derivative via algebraic relation and positivity, endpoint q=0 belongs source for √q but primitive differentiability at boundary separately, improper reciprocal endpoints separate. a rational, no arbitrary quartic radical.

## Derived acceptance keys and adversarial cases
∫dx/√(4−x²)=asin(x/2); ∫√(x²+1)=(x√(x²+1)+ln(x+√(x²+1)))/2; negative outer interval ln|x+√(x²−1)| derivative positive. Reject acosh wrong negative sign or missing affine scale.

## Public operation
calculus.quadratic_radical_integral (R): kind:circle|plus|minus,scale:Q,power:sqrt|reciprocal_sqrt,affine:[Q,Q] optional -> primitive:ExprResult,component_guards,derivative_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/quadratic_radical_primitive.rs (proposed)
- crates/kernel/tests/quadratic_radical_primitive_cal_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
