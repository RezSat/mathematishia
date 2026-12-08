# MAT-ALG-0502 — Exact FGLM conversion for verified finite-dimensional quotients

v1 | specification_drafted | algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0303, MAT-ALG-0213. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Given verified old reduced basis and finite quotient matrices M_i, target order approved. Priority queue starts1; pop smallest monomial m, skip if divisible by accepted leading monomial. Compute residue vector v_m from M_i product (commutation checked). If independent of accepted vectors add monomial/vector and enqueue x_i m; if dependent, exact coefficients c give relation m−Σ c_j b_j with leading m under target order; add leading monomial to pruning set. Deduplicate queue; terminate when frontier empty, ≤d independent monomials, ≤1+n d generated neighbors. Verify independence/dependence, residue reductions, target basis S-pairs and ideal equality both directions against original generators; reduced normal form final. d≤16, n≤4, cap queue128, terms/bit/work existing. No positive-dimensional conversion.

## Coordinator-derived public acceptance keys
I=<x²−y,y²−1>, quotient dimension4, target basis verified equal ideal; I=<x²,y²> dim4 nonradical; unit ideal [1]; I=<xy> reject infinite quotient. Forged relation vector, missing frontier or LM pruning invalid.

## Source and exclusive proposed ownership
groebner.rs fixed lex at baseline; requires reviewed order representation.
- crates/kernel/src/groebner_order.rs (proposed path)
- crates/kernel/tests/groebner_order_mat_alg_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## v2 dependency refinement
Prerequisite MAT-ALG-0602 now supplies the explicit bounded algorithm previously left at design level. Use it and verify its evidence before implementation. No readiness promotion.
