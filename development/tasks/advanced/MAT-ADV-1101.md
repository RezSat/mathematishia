# MAT-ADV-1101 — Finite permutation groups with complete bounded enumeration

v1 | specification_drafted | advanced | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0103. Owner assigns execution. Extended scope X-084.

## Mathematical contract and implementation algorithm
Represent permutations of {0,..,n−1} by bijective arrays, composition convention p∘q maps i→p[q[i]], inverse checked. Given generators, enumerate subgroup by BFS from identity multiplying by generators and inverses; store word witnesses, dedup canonical arrays. Completeness iff every known element times every generator stays in set, and every element word in generators. If cap reached return certified subset and lower bound, not group order. Orbit/stabilizer for chosen point: orbit images, subgroup fixing point, verify |G|=orbit*stabilizer via coset bijection; coset representatives and normality via conjugates all elements under cap. n≤8, group≤4096, word length≤4096, work cap. No Schreier–Sims scaling or arbitrary group presentation word problem.

## Derived acceptance keys and adversarial cases
Generators (01),(12) on3 produce S3 order6, orbit3, stabilizer2. Cycle (012) generates order3. Empty generators identity. Reject nonbijective array and incomplete closure order claim.

## Public operation
group.permutation_enumerate (finite): degree:N,generators:[[N]],point:N optional -> elements,word_witnesses,closure,order_or_lower_bound. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/permutation_groups.rs (proposed)
- crates/kernel/tests/permutation_groups_adv_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
