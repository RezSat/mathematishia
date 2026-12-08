# MAT-ODE-1202 — Two-dimensional triangular P1 finite elements for Poisson equations

v1 | specification_drafted | ode | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-1001, MAT-GEO-0901, MAT-LIN-0702. Owner assigns execution. Extended scope X-109.

## Mathematical contract and implementation algorithm
Input verified nonoverlapping triangulation of simple rational polygon, homogeneous Dirichlet, k>0 piecewise constant, forcing polynomial per triangle. For triangle map reference (u,v) via J=[b−a,c−a], gradients of shape functions N=(1−u−v,u,v) transformed J^-T, local K_ij=k |detJ|/2 grad_i·grad_j. Load integrate f*N_i exactly by simplex moments. Assemble sparse interior dofs, boundary vertices from certified mesh edges; SPD if mesh connected and every component touches Dirichlet (energy zero => piecewise constants equal, boundary0). Solve checked exact/validated sparse method, verify assembly and residual. Return discrete P1 field, energy; continuum error only for supplied verified polynomial exact solution via exact triangle integrals or future a posteriori bounds. Mesh n≤128 vertices, triangles≤256, interior≤64 existing solve caps, degree≤8.

## Derived acceptance keys and adversarial cases
Unit right triangle all boundary ->zero discrete field despite nonzero forcing; square with center interior and four triangles, k1,f1: center stiffness4, load1/3, center1/12. Reject inverted/overlapping mesh or zero algebraic residual called exact continuum.

## Public operation
pde.poisson_fem_2d (Q): vertices:[Vec],triangles:[[N,N,N]],diffusivity:Vec,forcing:[MVPoly] -> nodal_solution,assembly_residual,energy,continuum_error optional. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/fem_poisson_2d.rs (proposed)
- crates/kernel/tests/fem_poisson_2d_ode_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
