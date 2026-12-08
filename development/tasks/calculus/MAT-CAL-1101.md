# MAT-CAL-1101 — Complete rational primitive decision without logarithms

v1 | specification_drafted | calculus | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0309, MAT-ALG-0211. Owner assigns execution. Extended scope X-070.

## Mathematical contract and implementation algorithm
For rational R=N/D reduced, run certified Hermite reduction R=U'+V with V proper and square-free denominator (polynomial part integrated exactly into U). Rational derivative has no simple pole at any finite complex point: Laurent derivative coefficient at (x−a)^−1 is zero. If V≠0, square-free reduced denominator gives at least one simple pole with nonzero residue, so no rational primitive over C(x); if V=0 U is rational primitive. If V polynomial unexpectedly, integrate rather than reject. Verify exact reduced fraction, decomposition derivative identity and gcd numerator/denominator; negative certificate only after complete reduction. This does NOT imply nonelementary (logs may exist). For Q rational primitive suffices; if complex rational primitive exists then simple residues vanish and U∈Q(x) works. Guard original poles. Degree≤12, exact work.

## Derived acceptance keys and adversarial cases
1/x no rational primitive but elementary ln|x|; 1/x² ->−1/x; 2x/(x²+1) no rational primitive; derivative of x/(x²+1) rational yes. Reject incomplete Hermite as no.

## Public operation
calculus.rational_primitive_decide (Q): numerator:Poly,denominator:Poly -> rational_primitive_or_proved_no_rational_primitive,hermite_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/rational_primitive_decision.rs (proposed)
- crates/kernel/tests/rational_primitive_decision_cal_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
