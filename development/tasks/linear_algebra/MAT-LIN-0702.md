# MAT-LIN-0702 — Exact conjugate gradient reference and verified iterative residual bound

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0502, MAT-LIN-0701. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For symmetric positive definite rational A (verified LDL^T or sufficient strict diagonal dominance with positive diagonal), x0 rational, b rational. r=b−Ax, p=r. If r=0 exact solution. For k: α=(r·r)/(p·Ap)>0, x+=αp, r_new=r−αAp; if r_new=0 stop; β=(r_new·r_new)/(r·r), p=r_new+βp. Exact CG terminates in ≤n steps in exact arithmetic for SPD (independent theorem review); bit/work caps may stop earlier. Verify each recurrence and residual recomputed directly, require denominators positive, optional A-conjugacy witness. For strict diagonal dominance lower eigenvalue c=min_i(A_ii−Σ_{j!=i}|A_ij|)>0 by Gershgorin; ||x−x*||₂≤||r||₂/c, squared exact bound or rational sqrt enclosure. Return exact if residual0 else approximate with proven error if c available; no approximate convergence claim solely from residual. n<=64 sparse, steps<=64, LDL proof only <=8 existing caps; diagonal dominance enables larger. Floating implementation later requires separate stable recurrence/recomputed residual policy.

## Derived acceptance keys and adversarial tests
A=diag(2,3), b=(2,3), x0=0 ->(1,1) in ≤2 exact steps. A=[[4,1],[1,3]],b=(1,2) exact x=(1/11,7/11); c=2. A=I one iteration; indefinite [[1,2],[2,1]] rejected by SPD gate. Reject fake small residual or zero pAp.

## Source and ownership
ExactVector dot and ExactMatrix existing; sparse task prerequisite.
- crates/kernel/src/conjugate_gradient.rs (proposed path)
- crates/kernel/tests/conjugate_gradient_mat_lin_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
