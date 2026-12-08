# MAT-LIN-1303 — Certified SPD matrix square root and logarithm via polynomial series

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0801, MAT-LIN-0803, MAT-NUM-0501. Owner assigns execution. Extended scope X-145.

## Mathematical contract and implementation algorithm
For rational symmetric SPD A with certified spectral interval 0<a≤λ≤b, choose c=b (rational), X=I−A/c, spectrum [0,1−a/b], q=1−a/b<1. Principal matrix log A=ln c I−Σ_{k≥1}X^k/k; spectral theorem tail norm≤q^(N+1)/[(N+1)(1−q)]. Principal sqrt A=√c Σ_{k≥0} binom(1/2,k)(−X)^k; coefficient recurrence, for k≥1 abs≤1, tail≤q^(N+1)/(1−q). Compute exact rational matrix polynomial and outward scalar constants, bound each entry by operator norm error; verify SPD and spectral bounds, series and actual width. For inverse sqrt similar series only after reviewed coefficients. q near1 resource cap N512, n≤8, exact bit/work. No general nonsymmetric matrix log or branch across negative eigenvalues.

## Derived acceptance keys and adversarial cases
A=diag(1,4) sqrt diag(1,2), log diag(0,ln4); A=I exact; negative eigenvalue outside scope. Reject elementwise log/sqrt or unverified λ_min>0.

## Public operation
matrix.spd_function (R): matrix:Mat,function:sqrt|log,width:Q -> matrix_enclosure,spectral_and_series_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/spd_matrix_functions.rs (proposed)
- crates/kernel/tests/spd_matrix_functions_lin_1303.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
