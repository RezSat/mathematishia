# MAT-TRI-0301 — Rational trigonometric identity certificate

v1 | specification_drafted | trigonometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Single real angle u; replace sin u=2t/(1+t²), cos u=(1−t²)/(1+t²), tan u=2t/(1−t²), t=tan(u/2). Lower admitted rational expressions to Q(t), compare by cross multiplication while retaining original domain conditions. Identity for u≠(2k+1)π; separately evaluate original/target at omitted odd-π angles if defined. If either undefined there, report guard or mismatch; cannot infer equality of unrestricted partial functions from rational identity alone. Verify substitution algebra, denominator conditions and omitted cases. Degree<=16, nodes<=256.

## Independently derived public acceptance keys
sin²u+cos²u=1 all R; tan u cos u=sin u only cos u≠0; (1−cos u)/sin u=tan(u/2) only original defined domain, not at u=0; sin u=cos u not identity. Reject canceled poles.

## Source and ownership
trigonometry.rs and analytic_semantics.rs existing bounded special-angle operations.
- crates/kernel/src/trig_identity.rs (proposed new path)
- crates/kernel/tests/trig_identity_mat_tri_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
