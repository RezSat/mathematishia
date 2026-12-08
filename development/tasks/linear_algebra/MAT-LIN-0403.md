# MAT-LIN-0403 — Exact polynomial matrix inverse with determinant exclusions

v1 | specification_drafted | linear_algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0305, MAT-SEM-0302. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For Q[x] matrix A n≤4, compute det polynomial via prior verified Bareiss. If identically zero no generic inverse; else adjugate via exact minors, B=adj(A)/det A rational matrix. Verify A adj=adj A=det A I exactly; guard det≠0 on original domain, specialization at excluded zeros no inverse. Return rational-function matrix and exclusions, no arbitrary symbolic inverse or branch decisions. Cap degree8 entries, checked minor work.

## Independently derived public keys and adversarial cases
[[x,1],[1,x]] inverse 1/(x²−1)[[x,−1],[−1,x]], excluded ±1; diag(x,x) det x², inverse diag(1/x,1/x), x0 excluded. Reject canceled determinant holes.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/symbolic_inverse.rs (proposed path)
- crates/kernel/tests/symbolic_inverse_mat_lin_0403.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
