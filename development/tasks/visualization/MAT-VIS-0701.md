# MAT-VIS-0701 — Certified regular implicit graph cells with exact edge crossing

v1 | specification_drafted | visualization | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-VIS-0401, MAT-VIS-0302, MAT-NUM-0702. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Restrict polynomial F(x,y) on rectangle [a,b]×[c,d] with F_y strictly positive throughout (certified interval derivative lower>0), F(x,c)<0 and F(x,d)>0 for ALL x∈[a,b] (univariate Bernstein or exact sign certificate). Then for each x exactly one y by IVT/monotonicity, continuous graph by implicit function theorem; vertical edges each unique root, horizontal edges none. Similarly F_y negative reversed signs or swap x/y. Return graph cell with two exact edge root witnesses, orientation, tube enclosure and optional Lipschitz bound |dy/dx|≤sup|F_x|/inf|F_y|. This sufficient condition excludes hidden loops, no general marching-square topology; if fails subdivide or return uncertain, not no curve. Shared edges root identity via exact polynomial and selected root comparison; only join certified adjacent matching endpoints. Cap cells4096, depth16, degree<=6.

## Derived acceptance keys and adversarial tests
F=y−x on[0,1]×[-1,2] regular one graph endpoints(0,0),(1,1), derivative bound1. F=y²−x near y0 cannot prove F_y>0; unresolved. F=xy near origin singular. F=x²+y²−1 full enclosing square fails regular graph gate, no false empty. Reject sampled top/bottom signs and mismatched shared edge.

## Source and ownership
MAT-VIS-0401 research supplies theorem review; this is concrete regular graph sufficient slice.
- crates/kernel/src/regular_curve_cells.rs (proposed path)
- crates/kernel/tests/regular_curve_cells_mat_vis_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
