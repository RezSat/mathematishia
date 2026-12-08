# MAT-SER-0401 — Rational telescoping finite-sum certificates

v1 | specification_drafted | series | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0301, MAT-SEM-0302. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Admit rational t(k), candidate rational G(k), integer range m..n. Check G(k+1)−G(k)=t(k) via exact polynomial cross-products, ensure all original denominators and G defined for k∈[m,n+1] using certified root isolation plus integer membership (not requiring no real poles between integers). Then sum=G(n+1)−G(m); if range empty0. Search bounded candidates with prescribed denominator from shift factors and polynomial numerator degree≤8 via exact linear solve; failure unsupported not no antidifference. Infinite extension only with separate limit proof. Degree≤16 and shift count≤8.

## Independently derived public keys and adversarial cases
Σ_{k=1}^n 1/[k(k+1)]=1−1/(n+1) with G=−1/k; n3=3/4; range includes k0 invalid; rational pole at half integer not automatic integer-domain failure. Reject endpoint off-by-one.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/telescoping.rs (proposed path)
- crates/kernel/tests/telescoping_mat_ser_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
