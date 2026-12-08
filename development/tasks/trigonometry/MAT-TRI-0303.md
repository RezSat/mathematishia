# MAT-TRI-0303 — Real hyperbolic and inverse hyperbolic symbolic contracts

v1 | specification_drafted | trigonometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0103, MAT-NUM-0202. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Represent sinh=(exp x−exp(−x))/2, cosh sum/2, tanh=sinh/cosh (cosh>0 real). asinh x=ln(x+sqrt(x²+1)) all R, acosh x=ln(x+sqrt(x²−1)) x≥1, atanh x=1/2 ln((1+x)/(1−x)) |x|<1. Prove positivity of log arguments and principal ranges, inverse identities by algebra with positive exp. Add typed rule IDs with source conditions, no unconditional complex branch rewrites or numeric accuracy claim. Bound one expansion per step and nodes<=256.

## Independently derived public acceptance keys
sinh0=0,cosh0=1,tanh0=0,acosh1=0,atanh1 undefined; cosh²−sinh²=1; asinh(−x)=−asinh x. Reject acosh0 real, atanh2, forged positive argument.

## Source and ownership
Expr supports unary functions; new names/branch obligations require reviewed extension.
- crates/kernel/src/hyperbolic.rs (proposed new path)
- crates/kernel/tests/hyperbolic_mat_tri_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
