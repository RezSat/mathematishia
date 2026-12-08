# MAT-SEM-1201 — Certified rational powers and exponent laws with domain-sensitive rewrites

v1 | specification_drafted | semantics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0302, MAT-ALG-0202, MAT-ALG-0212. Owner assigns execution. Extended scope X-098.

## Mathematical contract and implementation algorithm
Real rational power x^(p/q), p∈Z,q positive reduced, define for x>0 via positive qth root then integer p; for x=0,p>0 value0, p≤0 undefined (respect existing zero-power policy); negative x only q odd, real odd root then integer power. Exact rational x lower to algebraic root polynomial t^q−x selected by monotonicity/sign, then exact algebraic power using exponentiation; q≤8,|p|≤32. For positive base prove exponent addition and composition by unique positive root and integer identities; negative bases only admit identities when explicit parity/domain proof, do not use general (x^a)^b=x^(ab). For symbolic x, return conditional rewrite guarded by proved positivity, odd denominator or zero branch; no expansion across partial domains. Complex principal power separate with exp(w Log z), not real negative convention. Verify root selection and source guards.

## Derived acceptance keys and adversarial cases
(-8)^(1/3)=−2 real; (-8)^(2/3)=4; (-8)^(1/2) undefined R; (x²)^(1/2)=|x|. (−1)^2 then ^(1/2)=1 versus (−1)^1=−1; reject general power composition.

## Public operation
expression.rational_power (R): base:Q_or_E,exponent:Q,assumptions optional -> exact_or_conditional_value,domain_and_root_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/rational_power_semantics.rs (proposed)
- crates/kernel/tests/rational_power_semantics_sem_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-002: [definedness-preserving rewriting](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
