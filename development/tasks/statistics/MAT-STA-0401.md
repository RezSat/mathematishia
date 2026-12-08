# MAT-STA-0401 — Certified Poisson PMF, CDF and quantile

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301, MAT-STA-0301. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
λ≥0 rational. λ=0 deterministic0. For k integer≥0 p_k=e^-λ λ^k/k!, exact symbolic and numeric enclosure via certified exp; recurrence p_(k+1)=p_k λ/(k+1). Finite CDF sum, upper tail bound after K when K+2>λ: p_(K+1)/(1−λ/(K+2)), use interval upper. Quantile min k CDF≥q via certified comparisons, q∈(0,1), q=1 ∞ for λ>0. If CDF enclosure overlaps q refine or conditional, never guess. λ≤128,k≤4096, cumulative work. Mean/var λ via series identities.

## Independently derived public keys and adversarial cases
λ1 p0=p1=e^-1, p2=e^-1/2; CDF1=2/e; λ0 CDF0=1; q1 unbounded λ>0. Reject wrong tail ratio, negative λ.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/poisson.rs (proposed path)
- crates/kernel/tests/poisson_mat_sta_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
