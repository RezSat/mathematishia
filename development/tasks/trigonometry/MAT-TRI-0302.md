# MAT-TRI-0302 — Degree/radian conversion and finite periodic interval restriction

v1 | specification_drafted | trigonometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRI-0101, MAT-NTH-0201. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Exact rational degrees d ↔ PiMultiple(d/180). For family x=π(a+k p), p>0 rational, interval endpoints πL,πU with rational L,U, solve k≥(L−a)/p and ≤(U−a)/p using exact floor/ceil, strict endpoints shift integer equality. Normalize negative period, deduplicate families by residue modulo p when common period; if different periods enumerate only finite requested interval and deduplicate exact values. Infinity returns family not finite list. General inverse-angle comparison remains MAT-TRI-0101. Cap 4096 enumerated points, use count without allocation before output.

## Independently derived public acceptance keys
180°=π; −90°=−π/2. sin x=0 on (0,2π] ->π,2π; x=π/2+kπ on [−π,π] ->±π/2. Reject zero period, reversed endpoints, strict endpoint included, excessive count.

## Source and ownership
trigonometry.rs PiMultiple, PeriodicFamily, solver/verifier.
- crates/kernel/src/trig_intervals.rs (proposed new path)
- crates/kernel/tests/trig_intervals_mat_tri_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-011: [complete affine periodic solving over R](../../research/07_TRIGONOMETRY.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
