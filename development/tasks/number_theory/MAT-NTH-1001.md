# MAT-NTH-1001 — Certified modular square roots over primes and square-free composites

v1 | specification_drafted | number_theory | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0301, MAT-NTH-0501. Owner manages implementation. Extended scope X-053.

## Mathematical contract and implementation algorithm
Validated prime p; reduce a; p2 or a0 direct. Euler criterion −1 proves no root, +1 proceed. p−1=q2^s,q odd. Find verified nonresidue z by bounded scan. c=z^q,x=a^((q+1)/2),t=a^q,m=s. While t≠1 find least i≥1 with t^(2^i)=1,i<m; b=c^(2^(m−i−1)); x←xb,t←tb²,c←b²,m←i. Invariant x²=a t,c order2^m,t order divides2^(m−1), m decreases. Verify x²=a; roots ±x complete by degree2. For square-free composite certified prime factorization use CRT on Cartesian product local roots, preflight count1024. Repeated prime factors unsupported. Nonresidue scan cap yields resource, never no roots.

## Derived acceptance keys and adversarial tests
a10,p13 roots6,7; a3,p7 none; a1,M15 roots1,4,11,14. Reject composite as prime and repeated factors.

## Proposed public route
number_theory.modular_sqrt (Z): value:Z,modulus:Z,prime_factor_certificate optional -> roots,completeness_or_unresolved,local_and_CRT_certificates. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/modular_sqrt.rs (proposed)
- crates/kernel/tests/modular_sqrt_nth_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
