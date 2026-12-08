# MAT-SEM-0302 — Exact guarded rational equivalence and identity normalization

v1 | specification_drafted | semantics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201, MAT-SEM-0203. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Lower univariate rational expressions to N/D with original source guards. Compare N1D2−N2D1 identically zero for value equality on common domain; separately prove domain equality via empty symmetric difference of guard sets, or implication for directed rewrite. If difference nonzero, provide rational witness from nonempty sign cell. Empty common domain distinguished from unrestricted equivalence; no universal transcendental equality. Verify polynomial operations and exact cell certificates; degree≤16, guards≤32.

## Independently derived public keys
(x²−1)/(x−1) and x+1 agree on x≠1 but not same domain; x/x and1 same issue; 1/(x−1) and1/(1−x) differ at2. Reject lost holes, sample-only equality.

## Source and proposed ownership
rational_function.rs, expand_polynomial.rs, poly_division.rs, guarded_rewrite.rs.
- crates/kernel/src/guarded_equivalence.rs (proposed path)
- crates/kernel/tests/guarded_equivalence_mat_sem_0302.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-002: [definedness-preserving rewriting](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
