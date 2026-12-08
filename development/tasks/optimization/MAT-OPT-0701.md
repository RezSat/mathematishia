# MAT-OPT-0701 — Exact two-phase revised simplex with Farkas and ray certificates

v1 | specification_drafted | optimization | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0401, MAT-LIN-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Standard form maximize c^Tx, Ax=b, x>=0, Q, m<=8,n<=16, full row rank or first remove redundant equations via verified row reduction (inconsistent witness if impossible). Flip rows with b_i<0. Phase I add artificial variables a_i≥0, basis I, objective maximize −Σa_i. For feasible basis B, x_B=B^-1b≥0, y solves B^T y=c_B, reduced cost r_j=c_j−A_j^Ty. If all r_j≤0 optimum with primal/dual cert. Else Bland smallest indexed nonbasic j with r_j>0; d=B^-1A_j; if all d_i≤0, direction x_j=1,x_B=−d gives feasible ray objective growth. Otherwise choose min x_Bi/d_i for d_i>0, ties smallest basic variable index, pivot, preserve feasibility. Exact linear solves and certificates. Phase I optimum<0 proves infeasible: y has A^T y≥0, b^Ty<0 (dual c original0), Farkas for Ax=b,x>=0. If optimum0, pivot zero artificial basics out using nonzero transformed original column; if none, corresponding redundant equality can be removed with verified row combination. Drop artificial columns, Phase II original objective. Bland anti-cycle theorem review; cap1024 pivots, exact bits, budget partial with feasible incumbent and no optimal claim. Inequality/unrestricted variables conversion slack and x=x+−x− separate checked adapter, certificates map back.

## Derived acceptance keys and adversarial tests
max 3x+2y, x+y+s=4, x+t=2, all nonnegative ->x2,y2,value10. x+a=1, x=2 inconsistent via Phase I. max x with x−s=0 nonnegative ray (1,1). Degenerate zero RHS tests Bland. Reject wrong ratio sign, infeasible initial basis, phase-I artificial remains positive, dual inequality failure.

## Source and ownership
ExactMatrix::solve, MAT-OPT-0101 optimum verifier and MAT-OPT-0401 witness; exact revised simplex not vertex enumeration.
- crates/kernel/src/exact_simplex.rs (proposed path)
- crates/kernel/tests/exact_simplex_mat_opt_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-036: [linear programming contract](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
