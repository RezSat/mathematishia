# MAT-CAL-0308 — Real quadratic-radical substitution domain design

v1 | research_required | calculus | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRI-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Derive bounded primitives for sqrt(a²−x²), sqrt(x²+a²), sqrt(x²−a²) and reciprocals with a>0. Choose substitution x=a sinθ on (−a,a), θ∈(−π/2,π/2), sqrt=a cosθ≥0; x=a sinhθ for plus; x=±a coshθ on separate outer components. Require inverse forms with branch guards and derivative verification; improper endpoints not included in derivative domain. Decide whether atan/asinh/acosh representation exists, and distinguish sign x for outer component. Deliver explicit formulas and proof, not generic integrator.

## Independently derived public acceptance keys
∫dx/sqrt(4−x²)=asin(x/2) on |x|<2; ∫dx/sqrt(x²+1)=asinh x; ∫dx/sqrt(x²−1)=acosh x for x>1 and −acosh(−x) for x<−1. Reject branch crossing/negative square root.

## Source and ownership
Reuse existing Integer/Rational, DomainExpression and EvaluationContext; inspect the pinned source tree and existing API/tests before implementation. No dedicated implementation claimed from file names alone.
- development/architecture/MAT-CAL-0308.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
