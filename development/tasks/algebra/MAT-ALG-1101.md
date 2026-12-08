# MAT-ALG-1101 — Certified multivariate saturation and elimination ideals

v1 | specification_drafted | algebra | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0901. Owner assigns execution. Extended scope X-065.

## Mathematical contract and implementation algorithm
Given I=<f_1,...,f_m> in Q[x] and polynomial g, introduce fresh variable u ranked above all x in lex; compute verified reduced basis of J=<f_i,1−ug>. Select basis elements independent of u; they generate I:g^∞ by elimination and localization. Proof: f in intersection gives representation in J, substitute u=1/g in Q[x,1/g] and clear denominators, so g^k f∈I. Conversely if g^k f∈I then f=u^k g^k f modulo 1−ug, hence f∈J. If g=0 saturation whole ring; if g nonzero constant saturation I. For ordinary elimination omit 1−ug and select elements independent of eliminated variables; must verify correct lex block ordering, both ideal inclusions in full basis, not merely drop coordinates. Guarded solving must retain g≠0; saturation gives Zariski closure, not exactly the open set. Cap n≤4 including fresh variable, m≤8, basis/terms/work per ordered Buchberger. Certificate full basis and filtered elements, optionally explicit cleared denominator exponent k for supplied membership.

## Derived acceptance keys and adversarial cases
I=<xy>,g=x -><y>; I=<x²>,g=x ->unit ideal; eliminate x from <x−y,y²−2> -><y²−2>. Do not assert x≠0 from saturated ideal alone. Reject wrong order, reused fresh name, omitted original guard.

## Public operation
polynomial.ideal_saturate (Q): generators:[MVPoly],guard:MVPoly,variables:[S] -> saturated_basis,elimination_certificate,original_guard. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/ideal_saturation.rs (proposed)
- crates/kernel/tests/ideal_saturation_alg_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
