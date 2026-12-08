# MAT-CAL-0301 — Rational infinity limits and horizontal/oblique asymptotes

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit nonzero Q polynomial denominator and rational function with finite excluded roots. At ±∞ compare degrees; zero numerator ->0; degree less ->0; equal ->lc ratio; greater -> signed infinity via leading ratio and parity of degree difference and direction. Polynomial division N=D Q+R yields polynomial asymptote Q and limit R/D→0 (horizontal degree0, slant degree1, higher explicitly polynomial). Finite holes do not affect tails. Verify exact degree/coefficient/division identity; no general L'Hôpital or oscillatory limit claim. Degree<=32, budget exact arithmetic.

## Independently derived public acceptance keys
(2x²+1)/(x²−3)→2 both tails; x³/(−x²)→−∞ at +∞, +∞ at −∞; (x²+1)/x asymptote y=x; 0/x→0. Reject zero denominator, wrong parity, infinite excluded set unsupported.

## Source and ownership
limits.rs existing finite rational and some analytic limits; audit current infinity routes before coding.
- crates/kernel/src/rational_infinity.rs (proposed new path)
- crates/kernel/tests/rational_infinity_mat_cal_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
