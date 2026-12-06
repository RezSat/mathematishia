# MAT-COV-0010 — Linear algebra: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/J.json`; no engine edits.

## Objective and mandatory audit approach
Inventory exact matrix/rank/vector implementations and exposure; check rectangular shapes, singular cases, field choice, exact recomposition and nullspace dimensions. Separate numerical stability and interval bounds from exact eigenstructure and symbolic entries.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Matrices.
- Vectors.
- Matrix arithmetic.
- Determinants.
- Inverses.
- Rank.
- Row reduction.
- Linear systems.
- Vector spaces.
- Linear transformations.
- Eigenvalues.
- Eigenvectors.
- Characteristic polynomials.
- Diagonalization.
- Matrix decompositions.
- Orthogonality.
- Projections.
- Exact and numerical linear algebra.
- Symbolic matrices.
- Tensor operations.

## Existing research (reuse rather than repeat)
- [12_LINEAR_ALGEBRA.md](../../research/12_LINEAR_ALGEBRA.md)
- [13_GEOMETRY.md](../../research/13_GEOMETRY.md)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-GEO-0101; MAT-NUM-0101; MAT-LIN-0101; MAT-GEO-0102; MAT-STA-0104

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
