# MAT-TRI-0401 — Certified inverse trig numerical branches and triangle ambiguity

v1 | research_required | trigonometry | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0303, MAT-NUM-0201, MAT-TRI-0101. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Design branch-aware bisection using sin increasing on [−π/2,π/2], cos decreasing on [0,π], atan via tan monotonic or ratio bounds; exact special endpoints ±1,0 and π multiples. Use rational interior bounds certified against π interval; near endpoints derivative small, accuracy target not fixed iteration guarantee. atan large via atan x=sgn(x)π/2−atan(1/x); branch proofs. SSA triangles: given angle A, opposite a and side b, solve sin B=b sin A/a, enumerate B and π−B with A+B<π, validate positive remaining side and original side law. Uncertain comparison => conditional/unsupported, not guessed count. Deliver numeric branch and exact family contract.

## Independently derived public keys and adversarial cases
asin1=π/2,acos−1=π,atan0=0; A30°,a=1,b=sqrt3 yields B60° or120° both admissible; A90°,a=1,b=2 impossible. Reject principal inverse used to discard second triangle.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- development/architecture/MAT-TRI-0401.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
