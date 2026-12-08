# MAT-LIN-0703 — Certified spectral isolation of rational symmetric matrices

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0101, MAT-ALG-0201, MAT-LIN-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Input symmetric Q matrix A size<=8. Compute verified characteristic polynomial, isolate ALL real roots with multiplicities; verify sum multiplicities n (spectral theorem) and no unresolved factors. For each eigenvalue λ algebraic root, output enclosure and multiplicity, optionally eigenspace solve over Q(λ) using embedded exact field and rank certificates. No numerical Jacobi needed for first exact slice. If requested singular values of rational M m,n<=8: compute symmetric Gram M^T M exact, isolate eigenvalues≥0 (PSD theorem), return nonnegative sqrt of each eigenvalue, including zeros by explicit shape min(m,n) convention (if m<n discard n−m guaranteed zero singular values only); exact rank from nonzero count. Condition number σmax/σmin if full appropriate rank, infinity if rank deficient. Verify polynomial and isolation, eigenvalue order, positivity and square root, don't assert numerical stability of forming f64 Gram. No full SVD vectors here.

## Derived acceptance keys and adversarial tests
A=[[2,1],[1,2]] eigenvalues1,3; A=diag(2,2) mult2. M=[[3,0],[0,4],[0,0]] singular4,3; M=[[1,1],[1,1]] σ2,0; zero matrix all0. Reject nonsymmetric input and missing multiplicity. Metamorphic trace equals sum eigenvalues (exact symbolic), determinant product, scaling singular values by |c|.

## Source and ownership
ExactMatrix and characteristic polynomial task; prior MAT-LIN-0402 research can use this as exact reference, not replace large numerical algorithms.
- crates/kernel/src/symmetric_spectrum.rs (proposed path)
- crates/kernel/tests/symmetric_spectrum_mat_lin_0703.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
