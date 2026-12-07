# MAT-CAL-0305 — Certified rational critical points and bounded interval extrema

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0301, MAT-ALG-0212. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
On closed rational [a,b] with source-defined rational function everywhere (prove no denominator/exclusion roots), use derivative numerator roots in interval, endpoints, exact algebraic value via selected root operations; compare values to determine all min/max ties. Constant derivative zero -> all points extrema. Sign chart derivative yields monotonicity; second derivative sign chart concavity, inflection only if concavity changes and function continuous. No global claim for open/unbounded/singular domains. Cap degree8, candidates<=32. Verify derivative certificate, candidate completeness via Fermat and compactness, value order and ties.

## Independently derived public acceptance keys
x² on [−1,2] min0 at0 max4 at2; x³ on [−1,1] critical0 not extremum, inflection0; x²−1 on [−1,1] max0 both endpoints; 1/x on [−1,1] invalid domain. Reject missed endpoint/tie.

## Source and ownership
differentiate_expr.rs, inequalities.rs, root isolation existing.
- crates/kernel/src/rational_extrema.rs (proposed new path)
- crates/kernel/tests/rational_extrema_mat_cal_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
