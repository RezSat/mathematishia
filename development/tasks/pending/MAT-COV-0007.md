# MAT-COV-0007 — Multivariate calculus and vector analysis: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/G.json`; no engine edits.

## Objective and mandatory audit approach
Audit multivariate derivative ordering, coordinate maps and Jacobian sign, regularity and constrained extrema. Split polynomial derivatives, boxes and certified stationary classification from general integrals/theorem applicability; state orientation and boundary requirements.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Partial derivatives.
- Total differentials.
- Multivariate chain rules.
- Gradients.
- Jacobians.
- Hessians.
- Directional derivatives.
- Multivariate limits.
- Critical points.
- Constrained optimization.
- Lagrange multipliers.
- Double and triple integrals.
- Coordinate transformations.
- Polar, cylindrical and spherical coordinates.
- Line integrals.
- Surface integrals.
- Divergence.
- Curl.
- Green's theorem.
- Stokes' theorem.
- Divergence theorem.

## Existing research (reuse rather than repeat)
- [09_MULTIVARIATE_MATHEMATICS.md](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- [13_GEOMETRY.md](../../research/13_GEOMETRY.md)
- [16_APPLIED_MATHEMATICS.md](../../research/16_APPLIED_MATHEMATICS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-GEO-0101; MAT-NUM-0105; MAT-MVC-0101; MAT-MVC-0102; MAT-MVC-0103; MAT-GEO-0102; MAT-GEO-0103; MAT-OPT-0101; MAT-IO-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
