# MAT-ALG-1301 — Bivariate monic Hensel lifting and exact complete factor recombination

v1 | specification_drafted | algebra | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0211, MAT-ALG-1103, MAT-ALG-0901. Owner assigns execution. Extended scope X-131.

## Mathematical contract and implementation algorithm
Input F∈Q[x,y] monic in x, deg_x≤8, deg_y≤8, square-free over Q(y)[x]. Find rational integer y0 in bounded deterministic grid for which f0=F(x,y0) square-free of same x-degree (monic ensures degree). Shift y←y+y0. Complete factor f0 over Q, retaining multiplicities1; if incomplete return unresolved. Every monic proper factor of F specializes to nonconstant monic factor of f0 (x-degree preserved). Enumerate nontrivial subset partitions f0=g0 h0, gcd1. Lift pair modulo y^(D+1), D=deg_y F: initialize G=g0,H=h0; for k=1..D compute E=[y^k](F−GH), degree_x<E deg F because leading x coefficient fixed. Solve h0 ΔG+g0 ΔH=E with deg ΔG<deg g0, deg ΔH<deg h0: ΔG=E*(h0^-1 mod g0) mod g0; ΔH=(E−h0ΔG)/g0 exact. Update G+=y^k ΔG,H+=y^k ΔH; verify product agrees through k and monic x. True monic factor pair has deg_y each≤D by degree additivity, and unique Hensel lift at each coefficient, so if exact product F at final lift, accept split; otherwise subset impossible. Recurse on split factors (specialization remains square-free); if all subsets tested with complete f0 factorization, irreducible over Q[x,y] by monic factor Gauss and degree proof. Pure y content cannot divide monic F except unit. Zero/nonmonic/repeated input outside slice; square-free over Q(y) proof may use good specialization existence. Caps subset masks≤256, lifts≤8, exact coefficient bits/work; no false irreducibility if caps.

## Derived acceptance keys and adversarial cases
F=(x+y+1)(x−y+2), at y0=0 coprime x+1,x+2 lift exact. F=x²−y, specialize y0=1 gives x±1 but finite lift not exact product, irreducible monic by exhaustive subset. F=x²−y² at y0=0 repeated reject specialization, y0=1 splits. Reject monic false, omitted mask or ignoring higher-degree product residual.

## Public operation
polynomial.factor_bivariate_hensel (Q): polynomial:MVPoly,variables:[S,S] -> factors,irreducibility_or_unresolved,specialization_lift_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/bivariate_hensel.rs (proposed)
- crates/kernel/tests/bivariate_hensel_alg_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
