# MAT-TRN-0401 — Certified continuous Fourier transform of one-sided exponential

v1 | specification_drafted | transforms | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0301, MAT-NUM-0301. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Convention F(ω)=∫R f(t)e^(−iωt)dt. f=e^(−a t)1_{t≥0}, a>0 rational, ω rational. Integrate exp(−(a+iω)t) primitive, limit at∞ zero by modulus e^-at. Return exact Gaussian rational 1/(a+iω), verify normalization and absolute integrability. For t^n e^-at n≤8 use integration by parts recurrence n!/(a+iω)^(n+1), boundary t^n e^-at→0 proved by exp series lower bound. Inverse transform not asserted from symbolic formula without theorem. No general Fourier/distributional result.

## Independently derived public keys and adversarial cases
a2,ω1 ->(2−i)/5; n1,a1,ω1 ->−i/2; ω0 agrees Laplace s0 when convergent. Reject a≤0, wrong sign convention.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/fourier_exponential.rs (proposed path)
- crates/kernel/tests/fourier_exponential_mat_trn_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
