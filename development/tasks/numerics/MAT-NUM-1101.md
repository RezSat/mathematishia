# MAT-NUM-1101 — Certified complex disk arithmetic and relative accuracy propagation

v1 | specification_drafted | numerics | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0701, MAT-NUM-0602. Owner assigns execution. Extended scope X-086.

## Mathematical contract and implementation algorithm
Represent closed disk center c∈Q(i), radius r≥0 rational. Addition c+d,r+s. Product center cd radius |c|s+|d|r+rs using outward rational upper norms. Inverse if lower bound |c|>r: center1/c, radius ≤r/(|c|(|c|−r)) with proven positive lower |c|, derived from |1/z−1/c|. Division multiply inverse. Rectangular enclosure center ±r; box to disk center midpoint, radius upper sqrt(sum halfwidth²). Dyadic center rounding adds norm of center error to radius, radius rounded upward; no loss of input uncertainty. Relative accuracy target r≤tol * lower |z| (lower=max(0,|c|_lower−r)); if contains0 relative accuracy not defined/attained, support absolute target separately. Verify every bound, cap precision1024,bits/exponent/work. No branch functions yet.

## Derived acceptance keys and adversarial cases
disk c=2,r=1/2 inverse center1/2 radius≤1/6; exact disk zero radius0; product of disks c=0,r=1 and d=0,s=2 radius2. Reject inverse disk containing0, downward radius rounding.

## Public operation
numeric.complex_ball_arithmetic (C): left:ComplexBall,right:ComplexBall optional,operation:add|multiply|inverse|divide,precision:N -> ball,error_and_accuracy_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/complex_ball.rs (proposed)
- crates/kernel/tests/complex_ball_num_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
