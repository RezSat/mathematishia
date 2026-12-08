# MAT-SOL-1002 — Boolean affine quantifier elimination with exact witnesses

v1 | specification_drafted | equations | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-1001, MAT-SEM-0203. Owner manages implementation. Extended scope X-051.

## Mathematical contract and implementation algorithm
Normalize finite Boolean affine formula to negation normal form: complement weak inequality strict opposite, equality complement disjunction of < and >. Bounded incremental DNF preflight products. Existential distributes over OR; project each conjunction by FME. Universal via ¬∃¬. Process innermost quantifier first, capture-avoiding bindings, empty disjunction false, empty conjunction true. Convert one free variable to exact intervals preserving openness; multiple free variables remain Boolean affine formula. Verify all logical transformations, each projection and rational existential witness when closed. Rational model exists for feasible rational affine constraints by constructive bound proof. Cap64 clauses,32 rows each,1024 derived total per elimination. No nonlinear atoms or general real closed field claim.

## Derived acceptance keys and adversarial tests
∀y∃z z>y true; ∃y∀z z≤y false; ∃y:(y<x and y>0) or y=2 all x. Reject swapped quantifiers, lost strictness.

## Proposed public route
sets.affine_quantifier_eliminate (R): formula:BooleanAst,quantifiers:[Quantifier],variables:[S] -> quantifier_free_formula_or_set,logic_and_projection_certificate. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/affine_quantifiers.rs (proposed)
- crates/kernel/tests/affine_quantifiers_sol_1002.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
