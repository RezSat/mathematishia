# MAT-SOL-1001 — Exact Fourier–Motzkin elimination for strict affine constraints

v1 | specification_drafted | equations | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0601. Owner manages implementation. Extended scope X-050.

## Mathematical contract and implementation algorithm
Represent finite rational affine atoms a·x≤b or <b; equality two weak constraints. For eliminated coordinate, zero coefficient rows retained, positive gives upper bound U, negative lower L. For each L,U pair derive L≤U, strict iff either original strict; record positive row multipliers cancelling variable. If one side absent no pairs. Constants evaluated exactly. Finite bounds admit witness iff max L<min U, or equality with all active bounds weak; choose rational midpoint/equal endpoint, unbounded one-sided choose finite rational beyond bound. Reconstruct witness in reverse elimination for rational retained assignment. Dedup only exact positive scaling with strictness retained. Cap4 variables,32 initial rows,1024 derived rows, cumulative budget. Return equivalent conjunction or contradiction or unresolved.

## Derived acceptance keys and adversarial tests
∃y y>x ∧ y≤2 ->x<2; y≥x ∧ y≤x all x; y>x ∧ y≤x empty. Reject negative row scaling and open endpoint witness.

## Proposed public route
sets.affine_project (Q): variables:[S],constraints:[AffineRelation],eliminate:[S] -> projected_constraints,projection_certificate,witness optional. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/fourier_motzkin.rs (proposed)
- crates/kernel/tests/fourier_motzkin_sol_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
