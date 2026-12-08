# MAT-NTH-1101 — Elliptic curve group arithmetic over rationals and prime fields

v1 | specification_drafted | number_theory | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201, MAT-ALG-0501. Owner assigns execution. Extended scope X-083.

## Mathematical contract and implementation algorithm
Short Weierstrass E:y²=x³+Ax+B over Q or verified F_p,p>3, require 4A³+27B²≠0. Typed point Infinity or affine, verify curve equation and field context. Negation (x,−y). If x1=x2,y1=−y2 return Infinity (includes doubling y0). Else slope m=(y2−y1)/(x2−x1) for distinct x, doubling m=(3x1²+A)/(2y1); x3=m²−x1−x2,y3=m(x1−x3)−y1. Verify denominators nonzero, output on curve, identity/inverse; associativity theorem independently reviewed, not inferred from samples. Scalar multiplication binary double/add nonnegative k, negative via negation. Optional finite-field point count exhaustive x∈F_p≤4096 using exact square roots/Euler criterion, include infinity and Hasse bound as reviewed check, not proof alone. No cryptography/security or large discrete log. k bit≤128, field/bit caps.

## Derived acceptance keys and adversarial cases
E:y²=x³−x over Q, (0,0) order2; E:y²=x³+1 over Q,(0,1) double=(0,−1), triple infinity. Over F5 latter nonsingular count6. Reject singular curve or off-curve point, division by zero on inverse.

## Public operation
number_theory.elliptic_group (structured): field:Q_or_prime,curve:[scalar,scalar],point:ECPoint,operation:add|multiply|count,second optional,scalar:Z optional -> point_or_count,curve_and_group_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/elliptic_curve.rs (proposed)
- crates/kernel/tests/elliptic_curve_nth_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
