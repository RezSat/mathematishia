# MAT-ADV-0701 — Integer Smith normal form and linear Diophantine systems

v1 | specification_drafted | advanced | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201, MAT-LIN-0401. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For integer A m×n<=8, compute unimodular U,V and diagonal D=U A V with nonnegative d_i, d_i|d_(i+1), trailing zeros. At pivot k choose nonzero smallest abs in trailing block, swap rows/cols. Use Euclidean division row/column adds to reduce entries in pivot column/row; if nonzero remainder swap into pivot, abs pivot decreases. When row/column cleared, if pivot fails to divide trailing entry a_ij, add row i to row k (introduces a_ij in pivot row while pivot column unchanged), apply column Euclidean reduction to create smaller nonzero pivot. Repeat until pivot divides entire trailing block, normalize sign, recurse; later operations preserve divisibility. Track elementary operations U,V, cap4096 operations and bits; termination by pivot decrease or advancement. Verify D diagonal, divisibility, U,V integer unimodular via det±1, exact product. Solve Ax=b via D z=U b, x=V z; each nonzero d divides rhs, zero row requires rhs0, free integer z for zero columns. Return complete affine integer lattice with basis, inconsistency witness failed divisibility. No rational RREF substituted for integer divisibility.

## Derived acceptance keys and adversarial tests
A=diag(2,3) ->SNF diag(1,6), determinant abs6; A=[[2,4],[6,8]] ->diag(2,4). 2x+4y=6 =>x=3−2t,y=t; 2x=1 impossible. Reject non-unimodular transformations and nondividing diagonal.

## Source and ownership
Integer Bézout, ExactMatrix, existing two-variable Diophantine draft.
- crates/kernel/src/smith_form.rs (proposed path)
- crates/kernel/tests/smith_form_mat_adv_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
