# MAT-LIN-0801 — Certified symmetric spectral counts by exact inertia and dyadic bisection

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0502, MAT-LIN-0701. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-014.

## Mathematical contract and implementation algorithm
For rational symmetric A n≤32, use congruence elimination to compute inertia of A−tI for rational t without characteristic polynomial. Maintain symmetric trailing matrix. If any nonzero diagonal pivot a, swap to first; block [[a,b^T],[b,C]] congruent diag(a,C−bb^T/a), count sign a, verify exact block identity. If all diagonals0 but offdiagonal c!=0, choose 2×2 block [[0,c],[c,0]], invertible with one positive one negative; congruence Schur complement C−B^T D^-1 B. If all entries0, remaining zeros. Sylvester inertia law gives # eigenvalues <t = negatives, =t zeros, >t positives. Global bound B=1+max row absolute sum gives strict [-B,B]. Bisect intervals with counts, exact midpoint eigenvalues as rational singleton multiplicity from zero inertia; track strict endpoint conventions. Stop width target for clusters, return interval and count; if multiple eigenvalues in one interval unresolved distinctness explicit (could repeated). No eigenvector or exact algebraic minpoly for large n, not floating stability claim. Verify congruence and counts for each query; cap512 bisections, exact intermediate bits, n32.

## Derived acceptance keys, adversarial and boundary cases
A=[[0,1],[1,0]], t0 uses 2×2 pivot inertia(1+,1−,0); eigen ±1. A=diag(2,2,3), t2 zero multiplicity2, negatives0; t5 all negative. Reject zero diagonal incorrectly singular, midpoint count double counted, nonsymmetric.

## Source and exclusive proposed ownership
Exact LDL SPD prior task, generalized indefinite congruence; sparse representation for larger input but actual n cap reviewed.
- crates/kernel/src/symmetric_inertia.rs (proposed path)
- crates/kernel/tests/symmetric_inertia_mat_lin_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
