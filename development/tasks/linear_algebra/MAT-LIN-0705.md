# MAT-LIN-0705 — Exact tensor axis permutation, contraction and Kronecker products

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0305. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Extend dense rational tensor shape rank<=4, element cap4096. Axis permutation explicit bijection π mapping output axis j to input π_j; compute row-major strides checked, output index maps back exactly. General contraction between tensors with ordered pairs (axisA,axisB) distinct per input, equal extents; free output axes A then B preserving original order; iterate all contracted indices and sum products. No implicit broadcasting. Kronecker matrix A⊗B shape (m_A m_B,n_A n_B), entries A_ij B_kl at (i*m_B+k,j*n_B+l). Verify shape, contraction independent sum and coordinate mapping. Zero-sized axes policy must match existing tensor representation (empty sum0, scalar rank0), no dimension overflow. For arbitrary symbolic tensor derivatives or covariance/contravariance separate work; this is exact finite arrays. Complexity O(output_elements*contracted_elements), charge before loops.

## Derived acceptance keys and adversarial tests
A=[[1,2],[3,4]], B=[5,6] row gives Kronecker 2×4 rows(5,6,10,12),(15,18,20,24). Contract matrix A with vector(1,0) ->(1,3). Permuting two axes twice identity; scalar contraction inner product. Reject repeated axis, incompatible extent, overflow shape.

## Source and ownership
MAT-LIN-0305 already provides initial single-axis contraction; extend multiple axes only.
- crates/kernel/src/tensor_ops.rs (proposed path)
- crates/kernel/tests/tensor_ops_mat_lin_0705.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
