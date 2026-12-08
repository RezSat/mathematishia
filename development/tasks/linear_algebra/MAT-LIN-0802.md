# MAT-LIN-0802 — Certified approximate symmetric eigenvectors and singular-vector subspaces

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0801, MAT-LIN-0703, MAT-NUM-0501. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-014.

## Mathematical contract and implementation algorithm
Given rational symmetric A, approximate rational vector v!=0 and λ∈Q, residual r=Av−λv. Spectral theorem yields distance to some eigenvalue ≤||r||₂/||v||₂ (prove expand in orthonormal basis). Use certified inertia intervals to locate all eigenvalues intersecting [λ−ε,λ+ε]; only claim association to unique isolated cluster if count proof. For gap g>0 between λ and all eigenvalues outside target cluster, ||(I−P_cluster)v||₂/||v||₂≤ε/g; no individual vector uniqueness in repeated cluster. Compute approximate candidate via inverse iteration (A−shift I)^-1 v exact rational then normalize by certified norm, round to rational dyadic, choose shift not eigenvalue; if singular shift solve exact nullspace. Candidate generation heuristic, certificate independent. For multiple vectors V, verify Gram closeness and residual column bounds, do not claim complete eigenspace solely from residual; count and independent dimension/angle needed. SVD reference using block symmetric [[0,M],[M^T,0]] eigenpairs ±σ, avoid f64 Gram squaring; reconstruct u,v and verify Mv−σu and M^Tu−σv, zero singular values separate nullspaces. Initial n≤16, iterations≤64.

## Derived acceptance keys, adversarial and boundary cases
A=diag(1,3),v=(1,0),λ1 residual0. v=(1,1),λ2 residual(-1,1),ε1 gives both eigenvalues possible, no unique. Repeated diag(2,2) arbitrary orthonormal basis, no unique vector. M=diag(3,4) singular values3,4 with standard vectors. Reject residual0 with v0, wrong gap, nonorthogonal full basis claim.

## Source and exclusive proposed ownership
Existing numerical QR research; this is independently certifiable residual/subspace slice.
- crates/kernel/src/spectral_residual.rs (proposed path)
- crates/kernel/tests/spectral_residual_mat_lin_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
