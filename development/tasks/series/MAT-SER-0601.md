# MAT-SER-0601 — Gosper polynomial degree bound and exact coefficient solve

v1 | specification_drafted | series | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0402, MAT-SER-0401, MAT-LIN-0301. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Input already verified shift-free Gosper normal form ratio r(k)=a(k)/b(k)*c(k+1)/c(k), a,b,c nonzero Q[k], gcd(a(k),b(k+j))=1 for j>=0. Solve a(k)X(k+1)−b(k−1)X(k)=c(k) exactly. Let B=b(k−1), A=a, d=max(degA,degB), m=deg c. For nonzero X degree n>=0 leading coeff x_n: if degA≠degB or leading coeff differ, lhs degree n+d, so n=m−d. Otherwise both degree d, leading coeff L same, leading cancels; coefficient of k^(n+d−1) is x_n*(L n + A_(d−1)−B_(d−1)). For d=0 A=B constants, formula for n>=1 gives degree n−1, X constant maps0. If coefficient nonzero then n=m−d+1; if zero, exceptional n0=(B_(d−1)−A_(d−1))/L must be nonnegative integer. Therefore degree bound max of valid nonnegative candidates, including exceptional n0 even if more cancellation; for d0,n0=0. If none no polynomial solution. Build linear system columns A(k)(k+1)^j−B(k) k^j for j=0..bound; verify exact solution or inconsistency. Recover R(k)=B(k)X(k)/c(k) and check r(k)R(k+1)−R(k)=1 as rational identity. This proves polynomial ansatz completeness under supplied normal form and reviewed Gosper theorem; finite summation still verifies original domains/endpoints, no automatic nonexistence if normalization absent. Degrees≤12, bound<=32; resource if exceeded.

## Acceptance fixtures and failure tests

A=B=1,c=1: X=k+C, bound1. A=2,B=1,c=1: X=1. A=k,B=k+1,c=1: X=−1; exceptional n=1: homogeneous X=k since k(k+1)−(k+1)k=0; all X=−1+Ck solve c=1. Verify X=−1 and X=k−1 separately. Verify candidates via identity. For A=B=1,c=k² bound3, X=k(k−1)(2k−1)/6. Reject missed exceptional n, negative degree as zero solution for nonzero c, forged coefficient row.

## Source and ownership

Exact RationalPolynomial and ExactMatrix; shift-free construction separate MAT-SER-0602.
- crates/kernel/src/gosper_polynomial.rs (proposed path)
- crates/kernel/tests/gosper_polynomial_mat_ser_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Acceptance-key clarification
The degree-one homogeneous witness is X=k, not k+1. The coefficient system is affine in this fixture; all solutions must be represented or explicitly choose and verify one.
