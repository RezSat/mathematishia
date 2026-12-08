# MAT-TRN-0804 — Certified real complete elliptic integrals K and E by power series

v1 | specification_drafted | transforms | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0101, MAT-NUM-0201, MAT-NUM-0501. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-011.

## Mathematical contract and implementation algorithm
Parameter m (not modulus k) rational 0≤m<1. K(m)=∫_0^{π/2}(1−m sin²θ)^−1/2 dθ, E(m)=∫sqrt(1−m sin²θ)dθ. Binomial expansion and ∫sin^{2n}=(π/2) C(2n,n)/4^n give K=(π/2)Σ a_n m^n,a_n=[C(2n,n)/4^n]^2, E=(π/2)[1−Σ_{n>=1} a_n m^n/(2n−1)]. Derive E coefficient from binomial(1/2,n)(−1)^n=−C(2n,n)/(4^n(2n−1)). Since 0<a_n≤1 and m<1, absolute tail after N≤m^(N+1)/(1−m) for both normalized series; tighter ratio bound optional. Uniform convergence for m<1 justifies integration, use exact π enclosure and signed tails. m=0 exact π/2 both; m=1 K divergent (near π/2 integrand sec θ), E=1; m>1 unsupported real branch. capN4096, near1 may resource; no AGM or complex continuation yet.

## Derived acceptance keys, adversarial and boundary cases
K0=E0=π/2; K1 diverges,E1=1; first coefficients K normalized1+m/4+9m²/64, E1−m/4−3m²/64. Reject confusing m vs k², tail ignoring π, m1 geometric division.

## Source and exclusive proposed ownership
Derived special-function extension; independent binomial integration proof review.
- crates/kernel/src/elliptic_complete.rs (proposed path)
- crates/kernel/tests/elliptic_complete_mat_trn_0804.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
