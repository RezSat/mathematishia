# MAT-TRN-0802 — Certified Bessel J of nonnegative integer order

v1 | specification_drafted | transforms | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-STA-0101. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-009.

## Mathematical contract and implementation algorithm
For integer n∈[0,16], rational real x with |x|≤16, define J_n(x)=Σ_{k>=0}(-1)^k (x/2)^(2k+n)/(k!(k+n)!). Compute initial (x/2)^n/n!, recurrence term_{k+1}=−term_k*x²/[4(k+1)(k+n+1)], exact rational. Once ratio<=q<1 for next and all following (denominator monotone), alternating tail for x≥0 or overall sign for x<0, absolute bound next term; alternatively geometric next/(1−q). Sum until width target or cap512. At x=0, J_0(0)=1 and J_n(0)=0 for n>0; symmetry J_n(−x)=(-1)^n J_n(x). Verify term recurrence/tail. Differential equation x²y''+xy'+(x²−n²)y=0 by coefficient recurrence, analytic solution normalization; not numerical derivative proof. No Y_n, complex branch or asymptotic large x in this slice.

## Derived acceptance keys, adversarial and boundary cases
J0(0)=1,J1(0)=0; J0(1) first terms 1−1/4+1/64−1/2304, next positive 1/147456 enclosure; J1 odd. Recurrence coefficient proof n=0; reject invalid n, tail before decreasing, huge x.

## Source and exclusive proposed ownership
Special-function scope extension, native exact rational reference.
- crates/kernel/src/bessel_j.rs (proposed path)
- crates/kernel/tests/bessel_j_mat_trn_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
