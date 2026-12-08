# MAT-NUM-1303 — Certified multidimensional box integration by adaptive interval subdivision

v1 | specification_drafted | numerics | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0702, MAT-NUM-0501, MAT-MVC-0103. Owner assigns execution. Extended scope X-142.

## Mathematical contract and implementation algorithm
For continuous admitted real expression f over rational box dimension d≤3, interval evaluate f(X)=[l,u], multiply by exact box volume; integrals in [lV,uV]. Partition largest contribution-width cell along longest rational side (tie stable index), recompute child ranges, sum exact outward. For polynomial use tensor Bernstein range or exact iterated integral fallback, no need subdivide already exact. Domain continuity and all-defined required; if range evaluator refuses on possible singularity, subdivide but unresolved cells cannot be dropped; no improper integral claim. Terminate target width or cap cells8192,depth24, shared work; report achieved bound. Optional midpoint Taylor certificate: with half-widths h_i and verified absolute Hessian entry bounds M_ij on the entire cell, the integrated linear Taylor term vanishes by symmetry; the absolute integrated remainder is bounded by V/2 Σ_ij M_ij h_i h_j. Use only this conservative bound; otherwise use interval range. Verify partition covers box, volume, range and sum.

## Derived acceptance keys and adversarial cases
∫_[0,1]^2 xy=1/4, ∫_[0,1]^3 1=1; degenerate side integral0 only if defined or explicit measure policy. f=1/(x−y) across diagonal unresolved not 0. Reject missing cell or midpoint sample used as bound.

## Public operation
numeric.integrate_box (R): source:E,variables:[S],box:Box,width:Q -> integral_enclosure,partition_and_domain_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/multidimensional_quadrature.rs (proposed)
- crates/kernel/tests/multidimensional_quadrature_num_1303.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
