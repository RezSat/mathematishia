# MAT-SER-0403 — Asymptotic expansion with explicit remainder bounds

v1 | specification_drafted | series | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For rational N(x)/D(x) at infinity substitute h=1/x, factor leading power h^m; series reciprocal via formal recurrence when constant denominator nonzero. Truncated S_N, exact residual R=N−D*S_N, establish bound on h∈(0,δ] using coefficient L1 and lower bound |D|≥|d0|/2 (choose δ small). Return expansion through requested order and explicit remainder C|h|^(N+1+m); distinguish formal vs asymptotic and direction for x→−∞. Degree≤16,N≤32. No general divergent special-function asymptotics.

## Independently derived public keys and adversarial cases
1/(x+1)=x^-1−x^-2+x^-3+O(x^-4) for x≥2, exact remainder −1/[x³(x+1)]; 1/(1−h) geometric remainder; reject O bound without domain or wrong order.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/asymptotics.rs (proposed path)
- crates/kernel/tests/asymptotics_mat_ser_0403.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
