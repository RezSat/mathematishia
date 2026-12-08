# MAT-MVC-0301 — Jacobian, total differential and multivariate composition

v1 | specification_drafted | multivariate | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit vector polynomial F:Q^n→Q^m, n,m<=4. Jacobian J_ij=∂F_i/∂x_j, total differential J dx, directional derivative grad·v (unit direction requires exact norm or nonunit directional convention explicit). Compose polynomial G and F using existing sparse substitution; verify J(F∘G)=J_F(G)J_G and coefficient identities. Hessian symmetric by polynomial mixed partials. Bound total degree<=8, terms<=256 and checked composition growth. No arbitrary analytic differentiability inference.

## Independently derived public acceptance keys
F=(xy,x²+y), at(2,3) J=[[3,2],[4,1]], direction(1,0) first component3; G(t)=(t,t²), derivative F1=t³ ->3t². Reject transpose order/zero direction normalization.

## Source and ownership
multivariate_derivation.rs, multivariate_polynomial.rs existing.
- crates/kernel/src/jacobian.rs (proposed new path)
- crates/kernel/tests/jacobian_mat_mvc_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
