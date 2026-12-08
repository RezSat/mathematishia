# MAT-CAL-0304 — Piecewise rational continuity and differentiability at rational joins

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Finite ordered disjoint real intervals with rational polynomial branch formulas and explicitly assigned rational boundary values. Verify interval partition and membership. At join c, one-sided limits branch evaluation, continuity iff both equal value. Derivative at join exists iff continuous and left/right difference quotient limits equal; interior derivative via existing polynomial differentiation. For endpoints only one-sided derivative explicitly labeled. No arbitrary symbolic guards or overlapping priority semantics in this slice. Cap32 branches, degree16.

## Independently derived public acceptance keys
|x| continuous at0, left derivative−1/right+1 no derivative; x² for x<0 and 0 otherwise derivative0 at0; jump step not continuous even though both branch derivatives0; hole undefined. Reject omitted join or wrong branch order.

## Source and ownership
absolute_equations.rs and limits.rs provide bounded piecewise/limit machinery; new piecewise calculus proposed.
- crates/kernel/src/piecewise_calculus.rs (proposed new path)
- crates/kernel/tests/piecewise_calculus_mat_cal_0304.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
