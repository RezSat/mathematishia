# MAT-ALG-1201 — Subproduct-tree multipoint evaluation and interpolation

v1 | specification_drafted | algebra | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-1103, MAT-NUM-0106. Owner assigns execution. Extended scope X-096.

## Mathematical contract and implementation algorithm
For distinct rational nodes x_i construct balanced product tree leaves (t−x_i); internal products exact checked. Reduce polynomial P mod root product then recursively remainder mod child; leaf constant P(x_i). For interpolation values y_i compute M'=derivative of root product, multipoint evaluate M'(x_i) nonzero for distinct nodes, weights w_i=y_i/M'(x_i). Recombine leaf constant w_i and internal S=S_L M_R+S_R M_L, root polynomial degree<n and values correct by Lagrange identity. Verify tree products, all remainder divisions, leaf values and reconstruction; direct Horner independent for small cases. Duplicate nodes reject (Hermite interpolation separate), zero nodes legal. Cap nodes≤64 if polynomial limits allow, degree and terms/bit/work preflight; use existing multiply/divide, not asymptotic speed claim.

## Derived acceptance keys and adversarial cases
nodes−1,0,2, P=t²+1 ->2,1,5; interpolation yields P. Single node returns constant; duplicate nodes conflicting invalid; reject root product missing factor.

## Public operation
polynomial.multipoint (Q): nodes:Vec,polynomial:Poly optional,values:Vec optional,mode:evaluate|interpolate -> values_or_polynomial,product_tree_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/multipoint_polynomial.rs (proposed)
- crates/kernel/tests/multipoint_polynomial_alg_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
