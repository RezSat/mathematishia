# MAT-NTH-1201 — Pocklington primality certificates and bounded recursive construction

v1 | specification_drafted | number_theory | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0301, MAT-NTH-0501. Owner assigns execution. Extended scope X-115.

## Mathematical contract and implementation algorithm
For n>2 odd, known factorization F of divisor n−1 with F>sqrt n (check F²>n), prime factors q of F with recursively verified prime certificates. For each q, witness a_q satisfying a_q^(n−1)≡1 modn and gcd(a_q^((n−1)/q)−1,n)=1. Pocklington theorem reviewed: any prime divisor p of n has order conditions forcing F|p−1, so p≥F+1>sqrt n, impossible composite. Need account q^e in F and n−1 valuation; condition gcd exponent removes full q order, proof. Verify F divides n−1, factor product/exponents and prime subcerts, modular powers, gcd. Generate by bounded factoring n−1 and witness scan; failure unresolved not composite. Composite witness actual divisor or Fermat violation only. Base small trial prime. Cap n bits256, recursion depth32, factors64, witness scan1024, shared work.

## Derived acceptance keys and adversarial cases
n13,n−1=12,F=4>sqrt13,q2,a2:2^12=1,2^6=12≠1 gcd11,13=1; n15 no certificate, divisor3. Reject F≤sqrt n, unproved q, cyclic cert.

## Public operation
number_theory.prime_certificate (Z): n:Z,certificate optional -> prime_or_composite_or_unresolved,verified_witness. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/pocklington.rs (proposed)
- crates/kernel/tests/pocklington_nth_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
