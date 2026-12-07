# MAT-TRN-0402 — Certified half-integer Gamma and Beta exact identities

v1 | specification_drafted | transforms | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0104, MAT-NUM-0201. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For positive half-integer n+1/2,n integer0..64, Γ(1/2)=sqrtπ via Gaussian integral theorem reviewed, Γ(n+1/2)=((2n)!/(4^n n!))sqrtπ by recurrence Γ(z+1)=zΓ(z). Beta positive integer/half-integer using Γ(a)Γ(b)/Γ(a+b), cancel exact rational factors and symbolic π powers. No numerical approximation presented exact; poles at nonpositive integers explicit unsupported/undefined per domain, negative nonintegers future continuation. Verify recurrence, factorial and exact symbolic exponent; cumulative bits.

## Independently derived public keys and adversarial cases
Γ(1/2)=sqrtπ, Γ(3/2)=sqrtπ/2, Γ(5/2)=3sqrtπ/4; B(1/2,1/2)=π, B(1/2,1)=2. Reject Γ0 or wrong π exponent.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/gamma_half.rs (proposed path)
- crates/kernel/tests/gamma_half_mat_trn_0402.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
