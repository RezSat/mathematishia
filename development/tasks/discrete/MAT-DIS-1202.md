# MAT-DIS-1202 — Bounded propositional SAT with checkable DPLL certificates

v1 | specification_drafted | discrete | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0401. Owner assigns execution. Extended scope X-119.

## Mathematical contract and implementation algorithm
Lower Boolean AST to CNF using Tseitin fresh variables and equivalence clauses for each gate, assert root true; verify original-variable assignments extend iff formula true. DPLL unit propagation: unit literal forced by clause with all other literals false, record reason; contradiction empty clause. Choose deterministic unassigned variable, branch true/false; SAT witness evaluate original formula directly, UNSAT proof tree both branches closed by conflict, unit steps replay. Pure literal optional only with reviewed satisfiability-preserving proof (not logical equivalence). Cap variables≤64, clauses≤256, nodes≤100000, proof bytes; resource unknown distinct. No general first-order logic or unverified external SAT solver.

## Derived acceptance keys and adversarial cases
(p∨q)∧¬p∧¬q unsat; p∨¬p sat all assignments but SAT not tautology proof (tautology check unsat negation). Reject missing branch or forged unit reason.

## Public operation
logic.sat_certified (finite): formula:BooleanAst,query:sat|tautology -> truth_status,assignment_or_unsat_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/dpll_sat.rs (proposed)
- crates/kernel/tests/dpll_sat_dis_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
