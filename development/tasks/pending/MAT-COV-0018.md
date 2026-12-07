# MAT-COV-0018 — Mathematical visualization: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/R.json`; no engine edits.

## Objective and mandatory audit approach
Audit existing graph surface and treat missing plot types as separate slices. Require discontinuity/asymptote separation, certified interval exclusion, bounded sampling and uncertainty; no line connection across poles, implicit branch completeness claims or unbounded interactive execution.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Function plotting.
- Parametric plots.
- Polar plots.
- Implicit plots.
- Inequality regions.
- Discontinuity detection.
- Asymptotes.
- Intersections.
- Extrema.
- Three-dimensional surfaces.
- Vector fields.
- Statistical plots.
- Interactive exploration.
- Accurate numerical sampling.
- Explicit visualization uncertainty.

## Existing research (reuse rather than repeat)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [20_GRAPHING_AND_VISUALIZATION.md](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-GEO-0101; MAT-NUM-0101; MAT-NUM-0102; MAT-NUM-0104; MAT-GEO-0102; MAT-GEO-0103; MAT-VIS-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
