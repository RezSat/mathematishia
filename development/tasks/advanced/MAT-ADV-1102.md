# MAT-ADV-1102 — Exact rational differential forms on affine coordinate charts

v1 | specification_drafted | advanced | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0301, MAT-MUL-1002, MAT-CAL-0801. Owner assigns execution. Extended scope X-085.

## Mathematical contract and implementation algorithm
Represent polynomial k-form in n≤4 variables by sparse map increasing index tuple→MVPoly, alternating orientation. Wedge merge disjoint index tuples with sign number of inversions, overlap zero; exterior d of a_I dx_I =Σ_j ∂_j a_I dx_j∧dx_I. Verify d²=0 and graded Leibniz by coefficient identities. Pullback under polynomial map x=φ(u): substitute coefficients and replace dx_i by Σ_j ∂_j φ_i du_j, wedge. For n≤3 integrate top form over oriented rational box by exact iterated moments, boundary Stokes on box sum faces with sign (−1)^(i−1) upper minus lower, verify d and pullback. No manifold atlas/global cohomology, rational coefficient forms only after guard admission, initial polynomial slice. Terms≤512, degree≤8.

## Derived acceptance keys and adversarial cases
d(x dy)=dx∧dy; dy∧dx=−dx∧dy; pullback dx∧dy by (u+v,u−v) =−2 du∧dv; on unit square ∫d(x dy)=1 boundary1. Reject wrong orientation or repeated index.

## Public operation
geometry.differential_forms (Q): form:PolynomialForm,operation:wedge|exterior_derivative|pullback|stokes,second optional,map optional,box optional -> form_or_integral,orientation_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/differential_forms.rs (proposed)
- crates/kernel/tests/differential_forms_adv_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
