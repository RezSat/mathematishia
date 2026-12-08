# MAT-SOL-0304 — Monotone exponential and logarithmic equations with affine argument

v1 | specification_drafted | equations | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0202. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Real exp(a x+b)=c with rational a,b,c, a≠0: c>0 unique (ln c−b)/a, c<=0 empty. ln(a x+b)=c -> (exp c−b)/a, with positive argument certified by exp positivity. a=0 evaluate constant or return conditional equality if exact constant comparison unresolved; undefined log nonpositive input. General base q>0,q≠1 by ln q; q=1 constant, q<=0 unsupported real power. Preserve source guards; return exact symbolic elementary expressions, not numerical exact. Prove injectivity and surjectivity on domains. Bound one operation and no mixed transcendental equation completeness.

## Independently derived public acceptance keys
exp(2x)=1 ->0; exp(x)=−1 empty; ln(2x−1)=0 ->1; ln(0) undefined. exp(0*x)=1 all, log(−2) undefined. Reject extraneous roots and numerical tolerance equality.

## Source and ownership
analytic_constants.rs has log_one and elementary identities; no broad solver asserted.
- crates/kernel/src/exp_log_equations.rs (proposed new path)
- crates/kernel/tests/exp_log_equations_mat_sol_0304.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
