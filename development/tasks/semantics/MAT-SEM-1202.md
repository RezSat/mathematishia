# MAT-SEM-1202 — Bounded proof-producing rewrite search and cost-ranked simplification

v1 | specification_drafted | semantics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0302, MAT-SEM-0203, MAT-CAL-0801. Owner assigns execution. Extended scope X-099.

## Mathematical contract and implementation algorithm
Use normalized source-bound expression state (Expr plus guards, domain, original source ID). Best-first graph search over existing checked local rewrite rules with bounded AST paths; each candidate rule verifier proves definedness/equality on original admitted domain, adds only conditions already entailed or returns explicit conditional result (conditional edges not unconditional equivalence). Dedup by canonical expression and guard serialization, not expression alone. Cost tuple (unsupported operation count, node count, depth, coefficient bits, stable serialization) configurable named strategy; never use cost as proof. Record parent edge and checked rule ID; return lowest visited valid cost state and proof chain; cap states256,depth8,per-state nodes4096. No global minimality claim. E-graph congruence optional later; branch-sensitive identities guarded. Reuse existing rewrite_domain_once, cancel_composite_inverse_once, analytic rules; no unverified rewrite from string.

## Derived acceptance keys and adversarial cases
(x²−1)/(x−1) simplifies x+1 with x≠1; sin²x+cos²x ->1 if verified; sqrt(x²) not x without x≥0. Cyclic inverse rules terminate by visited set. Reject dropped guard, arbitrary complexity-based equality.

## Public operation
expression.simplify_verified (R|Q): source:E,strategy:S,assumptions optional,max_states:N -> expression,conditions,checked_rewrite_path,search_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/proof_rewrite_search.rs (proposed)
- crates/kernel/tests/proof_rewrite_search_sem_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-002: [definedness-preserving rewriting](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
