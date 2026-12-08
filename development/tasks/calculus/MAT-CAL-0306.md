# MAT-CAL-0306 — Verified substitution and integration-by-parts templates

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit exact pattern F'(g(x))g'(x) for checked primitives F of polynomial, exp, sin, cos or real log(abs) derivative 1/u with nonzero u; detect structural or exact polynomial multiplier equality, compose and verify derivative on original component. Parts for polynomial P times exp(ax),sin(ax),cos(ax), a≠0: recurrence I(P,e)=P e/a−I(P',e)/a; sine/cos mutual recurrence from primitives −cos/a,sin/a. Each degree drops; a=0 separate polynomial. Retain guards, independent constants per component; no general pattern search completeness. Degree<=16, depth<=16. Reuse existing polynomial_analytic.rs for already supported cases; implement only missing templates/trace.

## Independently derived public acceptance keys
∫2x cos(x²)dx=sin(x²)+C; ∫x e^(2x)dx=e^(2x)(x/2−1/4)+C; ∫(2x)/(x²−1)dx=ln|x²−1|+C on components; wrong chain multiplier rejects. No claiming any unevaluated integral impossible.

## Source and ownership
elementary_integration.rs and polynomial_analytic.rs existing bounded parts/affine functions; source audit gate.
- crates/kernel/src/integration_templates.rs (proposed new path)
- crates/kernel/tests/integration_templates_mat_cal_0306.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
