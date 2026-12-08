# MAT-SOL-1202 — General real CAD projection/lifting theorem and exact-cell representation decision

v1 | research_required | equations | #185 | high risk | priority 76 | expert | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0802, MAT-SOL-1201, MAT-ALG-0803. Owner assigns execution. Extended scope X-101.

## Mathematical contract and implementation algorithm
This is a research decision, not implementation of full CAD. Resolve arbitrary y-degree and ≥3 variable projection beyond regular bivariate/last-affine slices. Compare Collins full projection (coefficients, discriminants/subresultants, resultants) versus reduced McCallum-style projection with well-orientedness and nullification restrictions. Deliver a theorem-level choice with exact hypotheses, delineability/sign-invariance proof obligations for every cell dimension, handling identically zero specialization, multiple roots, projection factor/content normalization and algebraic towers for sample points. Demonstrate a complete hand-worked 3-variable example including nullified section, plus a counterexample to a reduced projection without hypotheses. Specify cells as recursive base/section/sector descriptors, exact root function indices, sample field embeddings and certificate verifier; no claim all cells are rational boxes. Deliver separate follow-on tasks for projection, tower arithmetic, lifting, truth propagation and independent validation; if theorem unresolved, explicitly block full CAD rather than implement heuristic. Cap proposed variables3..4, degree≤4, budget proof tree; cite and check primary CAD theorem before release.

## Derived acceptance keys and adversarial cases
Example ∃z z²+x y=0 ->xy≤0 (one projection), next ∃y y>0 and xy≤0 ->x≤0. Exceptional x=0 nullification of xz−y requires section y0 all z, otherwise none. A reduced projection missing coefficient-zero branches must fail.

## Public operation
Research-only; do not advertise or implement general CAD until the theorem and representations are reviewed. Future typed public operation must preserve exact cells, guards, complete/partial distinction and resource limits.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- development/architecture/cad_general_review.md (proposed)

## Completion and acceptance
Deliver the stated theorem comparison, explicit hypotheses/counterexamples, exact representations, verifier and finite follow-on implementation tasks; no solved/readiness claim. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
