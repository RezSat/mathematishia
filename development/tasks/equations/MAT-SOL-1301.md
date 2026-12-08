# MAT-SOL-1301 — Complete bounded rational equations with nested principal square roots

v2 | specification_drafted | equations | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-1201, MAT-SOL-0802, MAT-SOL-1201, MAT-ALG-1101, MAT-SOL-1101. Owner assigns execution. Extended scope X-133.

## Mathematical contract and implementation algorithm
For real equation/inequality built from rational polynomials, rational operations and ≤2 nested principal square roots, lower each sqrt occurrence to fresh auxiliary y_i with y_i²=radicand_i and y_i≥0, topologically ordered so radicand uses earlier auxiliaries. For every denominator add nonzero guard before cross multiplication; inequalities multiply by squared denominator positive (N/D rel0 equivalent N*D rel0 for D≠0). Each original real x in domain has unique auxiliary values by principal root, and any lifted satisfying assignment reconstructs source evaluation. Use exact bivariate CAD for one auxiliary, affine-last CAD only when structure admitted; for two nonlinear auxiliaries rely on RUR for finite equality systems or return unresolved until general CAD. Verify original guards and relation at candidate points; completeness only if lifted quantified projection/finite solving complete. Do not repeatedly square without sign. Cap source nodes256, polynomial degree8, aux2, candidates≤64.

## Derived acceptance keys and adversarial cases
sqrt(x+1)=x -> x=(1+sqrt5)/2 only, negative conjugate violates x≥0; sqrt(x²)=x ->x≥0; sqrt(x)=−1 empty; sqrt(x)/x=0 excludes x0. Reject extraneous root from squaring or dropped denominator.

## Public operation
equation.radical_lifted (R): source:E,variable:S,relation:S -> solution:Set,lifted_constraints,domain_and_completeness_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/radical_lifting.rs (proposed)
- crates/kernel/tests/radical_lifting_sol_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Dependency reconciliation
The two-nonlinear-auxiliary finite equality branch depends explicitly on the RUR solver, and all positive-dimensional cases remain unresolved unless admitted CAD proves projection.
