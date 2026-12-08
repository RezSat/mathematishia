# MAT-ARI-1201 — Cross-cancelled checked rational arithmetic with intermediate-size guarantees

v1 | specification_drafted | arithmetic | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ARI-0301, MAT-NTH-0201. Owner assigns execution. Extended scope X-095.

## Mathematical contract and implementation algorithm
Review mathema::Rational operations and existing BigInt wrapper before editing. For a/b+c/d normalized b,d>0, g=gcd(b,d), u=b/g,v=d/g, n=a v+c u, h=gcd(|n|,g), result n/h over u*(d/h); since gcd(n,u v)=1, denominator reduced. For multiplication cancel g1=gcd(|a|,d),g2=gcd(|c|,b) before multiplying a/g1*c/g2 and b/g2*d/g1. Division by c/d only c≠0, inverse sign normalized. Check predicted bit lengths from operand bit counts before products, charge actual work/verification, never reject safe cancellation by checking uncancelled products if reduced path available. Zero special canonical 0/1. Checked API must coexist with legacy infallible scalar operations; do not hide resource error inside Add trait. Compare exact independent naive reference within safe sizes. Add property tests cross products and canonical gcd, cancellation-heavy cases, no new bigint dependency. Initial scope exact Q and context arithmetic, not arbitrary rational-expression simplification.

## Derived acceptance keys and adversarial cases
(2/3)+(5/6)=3/2; (large M/3)*(3/M)=1 even when uncancelled product would exceed intermediate cap (M coprime3). 1/6+1/15=7/30; 1/2−1/2=0/1. Reject zero denominator, false predicted resource success.

## Public operation
arithmetic.rational_checked (Q): left:Q,right:Q,operation:add|subtract|multiply|divide -> canonical:Q,checked_resource_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/checked_rational_arithmetic.rs (proposed)
- crates/kernel/tests/checked_rational_arithmetic_ari_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
