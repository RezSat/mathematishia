# MAT-ALG-0603 — Certified sparse Macaulay reduction for bounded F4 batches

v1 | specification_drafted | algebra | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0602, MAT-ALG-0404, MAT-ALG-0207. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Scope ONE exact F4 reduction batch, no F5 criterion, no full F4 completeness claim. Input ordered verified ring, current nonzero basis G and a list of pairs. Form each S(g,h) via lcm of LMs, normalized leading coefficients. Track each initial row as vector of polynomial multipliers of G. Symbolic preprocessing: collect every monomial in S rows; process largest unprocessed monomial m. If LM(g)|m, choose first g by stable index and insert normalized multiple (m/LM(g))*g as reducer row unless already present for m. Add all its tail monomials to worklist. Since tails strictly lower, finite under cap. Columns all collected monomials sorted descending. Sparse exact rational row elimination: reducer pivots first by descending monomial, then reduce S rows against these and accepted S pivots; normalized leading coefficient1. Every row operation updates multiplier vector. Extract nonzero S remainder rows whose leading monomial not divisible by any existing LM(G); verify actual polynomial reduction to ensure this condition. Return batch rows plus generator representations and processed pair IDs; if a remainder zero, certificate representation of original S in reducers with bounded leading monomials. Do not discard original pairs merely because matrix rank unchanged unless independent S reduction to zero proved. A later scheduler can integrate nonzero rows and recompute all pairs; final ideal equality and all S-pair zero tests mandatory. Caps pairs16, columns512, rows256, nonzeros<=32768, generator terms<=2048; exact arithmetic no floating pivot.

## Acceptance fixtures and failure tests

G=(x²−y,xy−1), S=yG1−xG2=x−y². In lex x>y pivot x, remainder x−y². For grlex y² leading, normalized y²−x. Duplicate pair harmless or rejected deterministically. Empty S rows zero certificate; cap refusal not zero. Mutate row coefficients, multiplier, column order, omitted reducer or pair ID. Verify resulting rows in original ideal by direct recomposition.

## Source and ownership

groebner.rs and multivariate_division.rs existing checked Buchberger; do not replace existing algorithm before equivalence and benchmarks.
- crates/kernel/src/macaulay_reduction.rs (proposed path)
- crates/kernel/tests/macaulay_reduction_mat_alg_0603.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
