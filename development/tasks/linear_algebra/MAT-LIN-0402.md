# MAT-LIN-0402 — Numerical symmetric eigenvalues and SVD design

v1 | research_required | linear_algebra | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0304, MAT-NUM-0308. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Choose symmetric real Jacobi or tridiagonal QR first, prove similarity updates, orthogonality and residual norms. Symmetric spectrum real; approximate eigenvalue residual bounds from ||Av−λv||/||v||, clusters and multiplicity need separate enclosure (not individual residual implies full spectrum). SVD via bidiagonalization/QR, avoid squaring condition via A^TA except reference tiny exact cases. Define rank thresholds relative to singular values and uncertainty, no exact rank claim. Deliver backend/precision decision, convergence/refusal and independent tests, follow-on bounded implementation.

## Independently derived public keys and adversarial cases
diag(2,3) eigenvalues2,3; [[2,1],[1,2]] 1,3; rectangular diag-like singular values3,0; clustered eigenvectors nonunique. Reject nonsymmetric input in symmetric slice, forged orthogonality.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- development/architecture/MAT-LIN-0402.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
