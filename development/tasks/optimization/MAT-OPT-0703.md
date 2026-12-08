# MAT-OPT-0703 — Exact convex quadratic KKT active-set enumeration

v1 | specification_drafted | optimization | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0303, MAT-LIN-0502, MAT-OPT-0401. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Minimize 1/2 x^T Hx+c^Tx with H symmetric positive definite certified LDL, Ax≤b, optional equality Ex=d, compact feasible set or any feasible with coercive H; n<=4,m<=12. Enumerate active inequality subsets of size≤n (with independent equality rows after elimination). Solve KKT block [H A_S^T E^T; A_S 0 0; E 0 0][x;λ;μ]=[-c;b_S;d] over Q; require λ>=0, all constraints, exact stationarity and complementary slackness (unselected multipliers0). Redundant active inequalities may be omitted because conic Carathéodory in quotient by equality span yields representation with ≤n independent active normals; theorem review. Any valid KKT cert sufficient for unique global minimizer by strict convexity and feasible direction inequality, no need exhaustive search to prove optimum. If no candidate, infeasibility only via independent Farkas cert, otherwise unsupported/invariant. Bound subsets<=794,n<=4, exact solves. No indefinite/nonconvex or nonlinear constraints.

## Derived acceptance keys and adversarial tests
min (x−2)²+(y−2)² s.t. x+y≤2 ->(1,1), multiplier2 for H=2I,c=(-4,-4), objective shifted2. min x² with x≥1 ->x1, λ2. Redundant constraints x≥1 twice, one multiplier sufficient. Reject negative λ, H semidefinite or missing stationarity.

## Source and ownership
Exact LDL and prior affine quadratic task; independent KKT theorem proof.
- crates/kernel/src/convex_qp.rs (proposed path)
- crates/kernel/tests/convex_qp_mat_opt_0703.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
