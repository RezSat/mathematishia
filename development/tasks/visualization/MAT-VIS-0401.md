# MAT-VIS-0401 — Certified curve topology research for regular implicit cells

v1 | research_required | visualization | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-VIS-0302, MAT-SOL-0306. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Develop topology guarantee only for certified regular cells: interval gradient component excluding0 yields monotonic slice, establish exact boundary crossing counts and sign pattern sufficient for unique arc via implicit function theorem plus global no-hidden-loop condition; split cells where conditions fail. Treat singular points, tangencies, multiple components and shared edges separately; no marching-squares heuristic labeled topology. Compare CAD-based exact topology for polynomial low degree vs interval proof. Deliver reviewed sufficient theorem, representation of unresolved cells and implementation slices.

## Independently derived public keys and adversarial cases
circle cell with two transverse crossings and nonzero gradient component regular; xy saddle at origin unresolved; small oval wholly inside cell invalidates boundary-only inference. Reject connecting four crossings arbitrarily.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- development/architecture/MAT-VIS-0401.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
