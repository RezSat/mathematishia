# MAT-TRN-0803 — Certified real Airy Ai and Bi via convergent ordinary-point series

v1 | specification_drafted | transforms | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0601, MAT-NUM-0501. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-010.

## Mathematical contract and implementation algorithm
For y''=x y, coefficients c_2=0, c_(k+2)=c_(k−1)/[(k+2)(k+1)] for k>=1. Fundamental solutions U with c0=1,c1=0 and V c0=0,c1=1, coefficients nonzero only indices0 mod3,1 mod3. For rational |x|≤8 evaluate each subsequence by recurrence term_{j+1}/term_j=x³/[(m+3)(m+2)] for current exponent m, denominator increases; once absolute ratio≤q<1 tail ≤next/(1−q). Ai(0)=1/[3^(2/3)Γ(2/3)], Ai'(0)=−1/[3^(1/3)Γ(1/3)]; Bi(0)=sqrt3 Ai(0), Bi'(0)=−sqrt3 Ai'(0), standard normalization requires primary reference review (e.g. NIST DLMF Airy definitions) before implementation. Enclose constants via positive gamma and exact powers, evaluate Ai=Ai0 U+Ai'0 V, Bi similarly. Width and error propagation explicit; cap256 subsequence terms, no complex/large asymptotic or zeros.

## Derived acceptance keys, adversarial and boundary cases
U=1+x³/6+x^6/180+..., V=x+x⁴/12+x^7/504+...; at0 U1,V0; verify ODE coefficients. Ai0 positive,Ai'0 negative; Bi0=sqrt3 Ai0. Reject incorrect recurrence denominator (m+3)(m+2), approximate initial normalization unverified.

## Source and exclusive proposed ownership
Dossier ALG-065 special-function framework; explicit primary normalization review remains, not claim prior source contains Airy.
- crates/kernel/src/airy_functions.rs (proposed path)
- crates/kernel/tests/airy_functions_mat_trn_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Reference verification addendum
External reference check: NIST DLMF §9.2, equations 9.2.1 and 9.2.3–9.2.6, https://dlmf.nist.gov/9.2, opened in this session. The stated Airy equation and initial constants agree; independent algorithm review remains.
