# MAT-NTH-1202 — Exact quadratic number-field integers, trace, norm and ideal lattices

v1 | specification_drafted | number_theory | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0402, MAT-ADV-0701, MAT-NTH-0203. Owner assigns execution. Extended scope X-116.

## Mathematical contract and implementation algorithm
For square-free integer d≠0,1 with verified factorization, K=Q(√d), ring of integers basis 1,ω where ω=(1+√d)/2 if d≡1 mod4 else √d (quadratic integer theorem review). Relation ω²=ω+(d−1)/4 or ω²=d. Represent integer pair a,b, multiply exactly via relation, trace and norm from conjugate (trace2a+b or2a; norm a²+ab+(1−d)b²/4 or a²−db²). Principal ideal (α) lattice columns α,αω, determinant norm absolute; verify nonzero norm for α≠0. For supplied full-rank integer lattice basis columns U, check stable under ω by integer solve U^-1 Mω U integral, then ideal. Index |det U|, membership exact integer coordinates. Sum ideals via integer HNF/SNF lattice span (derive from Smith transformation); product generated pair products. No general class group, ideal factorization or nonquadratic integral basis. d abs≤10^6, bits/work.

## Derived acceptance keys and adversarial cases
d5 ω²=ω+1, normω=−1 unit; d−1 Gaussian, principal(1+i) index2. Lattice span(2,0),(0,1) in Z[i] not ideal since i*i=−1 not member. Reject nonsquarefree d.

## Public operation
number_theory.quadratic_ideal (structured): radicand:Z,basis:[[Z]],operation:validate|norm|membership,element:[Z,Z] optional -> ideal_status,index,membership_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/quadratic_integer_ring.rs (proposed)
- crates/kernel/tests/quadratic_integer_ring_nth_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
