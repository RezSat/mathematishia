# MAT-STA-0403 — Exact binomial tests and multiple-comparison correction

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0102. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Binomial null n≤512,p0∈[0,1], observed k integer; one-sided p lower=Σ_{j≤k}p_j, upper=Σ_{j≥k}p_j. Two-sided define explicitly probability-ordering sum of masses≤observed mass (ties included), not 2min tail unless alternate named convention. Reject α outside(0,1), choose decision p≤α. Multiple m tests Bonferroni adjusted min(1,m p_i); Holm sort p ascending, adjusted max previous and (m−rank+1)p, preserve original order. Model assumptions explicit; no CI claim until inversion algorithm reviewed. Exact rational sums and tie comparisons.

## Independently derived public keys and adversarial cases
n=2,p=.5,k0 lower1/4,upper1,two-sided1/2; k1 two-sided1; p0=0,k>0 observed impossible p0 under null, p-value0 under ordering. Holm p=.01,.04,.03 adjusted .03,.06,.06. Reject tie exclusion.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/exact_tests.rs (proposed path)
- crates/kernel/tests/exact_tests_mat_sta_0403.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
