# MAT-NUM-0804 — Gaussian quadrature with exact algebraic nodes and polynomial error theorem

v1 | specification_drafted | numerics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0201, MAT-ALG-0212, MAT-CAL-0303. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-018.

## Mathematical contract and implementation algorithm
Legendre polynomials P0=1,P1=x,(n+1)P_(n+1)=(2n+1)xP_n−nP_(n−1). For n≤4 exact isolate n simple roots in(-1,1) and prove via orthogonality theorem independently reviewed. Weight w_i=2/[(1−r_i²)(P_n'(r_i))²]>0 as exact algebraic expression, verify all moments Σ w_i r_i^k=∫_-1^1 x^k (0 odd,2/(k+1) even) for k=0..2n−1 using exact algebraic arithmetic or rational trace, so quadrature exact degree≤2n−1. Affine transform [a,b], factor halfwidth. For C^{2n} f on [-1,1], rigorous error bound M/(2n)! ∫∏(x−r_i)² dx using Hermite interpolation remainder theorem; product monic normalized P_n, integral exact rational from coefficients. On [a,b] include h^(2n+1) scaling. If derivative bound unavailable, approximate estimate only or fallback certified adaptive quadrature. n≤4, exact algebraic result may resource, no approximate weights labeled exact.

## Derived acceptance keys, adversarial and boundary cases
n1 root0,weight2; ∫_-1^1 x² true2/3, estimate0, M2=2 bound2/3. n2 roots±1/√3,weights1, integrates x³ zero and x²2/3 exactly. n2 x⁴ estimate2/9,true2/5,error8/45. Reject missing scaling and arbitrary error estimate.

## Source and exclusive proposed ownership
Root isolation, algebraic arithmetic and polynomial derivative bounds; new quadrature method.
- crates/kernel/src/gauss_legendre.rs (proposed path)
- crates/kernel/tests/gauss_legendre_mat_num_0804.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
