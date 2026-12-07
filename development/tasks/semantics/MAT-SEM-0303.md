# MAT-SEM-0303 — Real positive logarithm and exponential rewrite rules

v1 | specification_drafted | semantics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0203. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Typed rules exp(a+b)=exp a exp b for defined real values, log(ab)=log a+log b only positive a,b, log(a^r)=r log a for positive a/r rational, exp(log a)=a on a>0, log(exp a)=a real. Preserve source guards; unknown positivity yields conditional result with explicit premise. Verify rule ID, exact bound operands, condition implication; one step, nodes≤256. No complex principal branches.

## Independently derived public keys
log((-2)(−3)) defined but split invalid; log(exp(−2))=−2; exp(log x)=x only x>0; log(x²)=2log x not valid for negative x. Reject wrong domain.

## Source and proposed ownership
analytic_constants.rs, conditional_rewrite.rs.
- crates/kernel/src/exp_log_rules.rs (proposed path)
- crates/kernel/tests/exp_log_rules_mat_sem_0303.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-002: [definedness-preserving rewriting](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
