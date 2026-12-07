# MAT-ALG-0302 — Complex polynomial root-count certificate design

v1 | research_required | algebra | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0201. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Resolve argument-principle counting for Q[i][z] on rational rectangles with positively oriented edges. Parameterize edge z=a+bt; compute exact Re/Im polynomial in t, detect common real zero on closed [0,1] via gcd/Sturm including corners; reject boundary roots. Select ray avoiding vertex images, count oriented crossings of Im(rotated p)=0 with Re>0, using multiplicity/sign on both sides; tangencies contribute zero, check winding sign via z example. Compare Cauchy-index alternative; derive endpoint/corner convention and full proof before implementation. Then isolate by splitting with nonroot boundaries; global Cauchy square and degree count, multiplicities via square-free factorization. Cap degree8, subdivisions4096, exact bit limits; resource not no roots.

## Independently derived public acceptance keys
z²+1 in square (−2,2)^2 count2; upper half rectangle y∈(1/2,3/2) count1; z on boundary reject; z² count2 with multiplicity; conjugate symmetry. Require independent signed crossing proof and primary theorem check.

## Source and ownership
real_root_isolation.rs is real-only; polynomial_solution_set.rs has unresolved higher-degree complex factors.
- development/architecture/MAT-ALG-0302.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
