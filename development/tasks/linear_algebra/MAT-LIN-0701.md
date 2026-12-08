# MAT-LIN-0701 — Sparse CSR matrices and exact matrix-vector product

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Define SparseMatrix<Q> shape (m,n), CSR row_ptr length m+1 with row_ptr[0]=0,last=nnz, nondecreasing; col_idx sorted strictly within row, values nonzero. From triplets validate indices before allocation, sum duplicate entries exactly, drop zero, stable order. Exact matvec y_i=Σ values[k]*x[col_idx[k]], O(nnz+m), transpose via count/prefix sums then fill stable sorted row IDs; sparse addition merge sorted row runs. Sparse multiplication only bounded Gustavson accumulation per row using ordered map, check nnz growth before insertion, no dense default. Verify every coordinate by sparse coefficient identities or small independent dense oracle, shape and canonical representation. n,m<=512, nnz<=8192, multiplication output nnz<=8192; exact scalar caps; existing ExactMatrix dimension16 unchanged. No unbounded sparse solve yet.

## Derived acceptance keys and adversarial tests
Triplets (0,1,2),(0,1,−2),(1,0,3) -> one entry (1,0,3), A*(4,5)=(0,12); rectangular transpose correct, empty row allowed, zero-dimensional matrix policy explicit. Reject col out of bounds, nonmonotone ptr, duplicate canonical entries, zero stored, nnz explosion. Metamorphic A(x+y)=Ax+Ay, transpose twice identity.

## Source and ownership
ExactMatrix::new, rows, multiply, transpose and limits read; new sparse representation separate.
- crates/kernel/src/sparse_matrix.rs (proposed path)
- crates/kernel/tests/sparse_matrix_mat_lin_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
