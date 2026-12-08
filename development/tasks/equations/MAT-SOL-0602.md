# MAT-SOL-0602 — Certified quadratic-in-y projection for monic discriminant-simple cells

v1 | specification_drafted | equations | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0601, MAT-ALG-0205, MAT-ALG-0212. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Admit P_i=y²+b_i(x)y+c_i(x) monic, b_i,c_i∈Q[x] degree<=2 plus affine-in-y atoms. Projection add nonzero discriminants Δ_i=b_i²−4c_i, pairwise resultants Res_y(P_i,P_j), and affine leading coefficients; affine-affine projections reuse. Reject any pair of distinct quadratics with identically zero resultant unless first factor/deduplicate via verified Q(x)[y] gcd; identical polynomials dedup. For open x cells Δ sign fixed. If Δ<0 no real roots and P>0; if Δ>0 roots continuous r±=(-b±sqrtΔ)/2, order within each pair fixed; distinct atom roots cannot meet where resultant nonzero, so sample algebraic root order extends to entire cell. Δ≡0 allowed: one double root -b/2 with sign≥0; resultant with other atoms still required. At point x=α evaluate coefficients via exact selected-root arithmetic, solve quadratic discriminant and root witnesses in embedded real fields, handle affine degree drop; evaluate sign sectors by leading sign and multiplicity. Verify all root branch orderings and resultant certificates, atom truth and stack quantifiers as MAT-SOL-0601. No general projection theorem, no nonmonic quadratic with degree drop (future slice). ≤4 quadratics, 4 affine, ≤128 x cells,1024 lifted cells. Incomplete exact algebraic order -> partial/unsupported, never existential no.

## Acceptance fixtures and failure tests

∃y y²+x=0 ->x≤0; ∀y y²+x≥0 ->x≥0; ∃y [y²−x=0 ∧ y>1] ->x>1 (resultant with y−1 at x1); ∃y [y²−1=0 ∧ y²−x=0] ->x=1. Repeated (y−x)²≥0 all x,y. Reject identically shared factor not handled and lost double roots.

## Source and ownership

Reuse resultant, selected real root arithmetic and MAT-SOL-0601 cell data. Broader CAD nullification/delineability remains open.
- crates/kernel/src/cad_quadratic_y.rs (proposed path)
- crates/kernel/tests/cad_quadratic_y_mat_sol_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
