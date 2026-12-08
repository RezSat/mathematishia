# MAT-SOL-1201 — Three-variable semialgebraic elimination with a last affine coordinate

v1 | specification_drafted | equations | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-1001, MAT-SOL-0802. Owner assigns execution. Extended scope X-100.

## Mathematical contract and implementation algorithm
Admit Boolean conjunction (or bounded DNF) of atoms a(x,y) z+b(x,y) rel0 with Q[x,y] coefficients degree≤4, plus x,y-only atoms. Eliminate ∃z by enumerating sign cases of each a: a=0 reduces to b relation; a>0 or <0 yields lower/upper bound −b/a with orientation reversed as necessary. Equality both weak, disequality split DNF; pairwise compare lower≤upper with strict flag, clear denominators using branch-certified positive product, obtain polynomial relations in x,y. Prove pointwise equivalence via finite bound witness as FME, then use normalized bivariate CAD MAT-SOL-0802 to eliminate ∃y or ∀y with x free. Universal z complement-existential-complement, preserve quantifier order. Bound sign assignments3^m≤243,m≤5, DNF≤128, total polynomial atoms/degrees and CAD limits. Partial if any sign case or CAD fiber unresolved. No general three-variable polynomial CAD.

## Derived acceptance keys and adversarial cases
∃y∃z: y>x,z>y,z<0 ->x<0; ∃z:xz=1 ->x≠0 (y unused); ∃y∃z: y²=x,z>0,z≤y ->x>0. Reject multiplication by unknown coefficient sign or dropped a=0 case.

## Public operation
sets.semialgebraic_affine_last (R): variables:[S,S,S],formula:BooleanAst,quantifiers:[Quantifier] -> parameter_set,sign_case_and_projection_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/cad_affine_last.rs (proposed)
- crates/kernel/tests/cad_affine_last_sol_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
