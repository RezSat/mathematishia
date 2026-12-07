# MAT-ALG-0301 — Canonical real algebraic minimal polynomial and root index

v1 | specification_drafted | algebra | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0202, MAT-ALG-0211. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Given selected root witness (square-free monic f, isolating interval), require complete factorization over Q from bounded factorizer. Exactly one irreducible factor has Sturm count1 inside interval; choose it, normalize to primitive integral positive leading polynomial. Root index = distinct real roots strictly below selected interval (use strict Cauchy bound and Sturm count). Pair (primitive polynomial,index zero-based ascending) is canonical: minimal polynomial unique up to scalar; same root has same index. Verify factor certificate, selected interval, count below and identity. If unresolved cofactor could contain root, no canonical key; retain noncanonical witness. Degree<=8, source cap applies; no structural equality of arbitrary unverified claims.

## Independently derived public acceptance keys
sqrt2 from (x²−2)(x−3) and x²−2 gives (x²−2,1); −sqrt2 index0; rational 3/2 gives (2x−3,0). Reject wrong index, nonminimal product, unresolved cofactor promoted, wrong conjugate.

## Source and ownership
Reuse prior MAT-ALG-0202 and bounded factorization drafts; actual algebraic.rs supports quadratic roots only per audit.
- crates/kernel/src/real_algebraic.rs (proposed new path)
- crates/kernel/tests/real_algebraic_mat_alg_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
