# MAT-COV-0008 — Sequences, series and transforms: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/H.json`; no engine edits.

## Objective and mandatory audit approach
Inventory existing exact finite sequences before new work. Distinguish formal and analytic series, convergence certificates, transform domains, inverse ambiguity, branch and special-function poles; require explicit truncation error for approximate results.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Arithmetic sequences.
- Geometric sequences.
- Recurrence relations.
- Finite summations.
- Infinite series.
- Convergence tests.
- Power series.
- Taylor series.
- Maclaurin series.
- Fourier series.
- Fourier transforms.
- Laplace transforms.
- Inverse transforms.
- Z-transforms.
- Generating functions.
- Asymptotic expansions.
- Special functions.
- Gamma functions.
- Beta functions.
- Other mathematically justified special-function capabilities.

## Existing research (reuse rather than repeat)
- [10_SERIES_AND_TRANSFORMS.md](../../research/10_SERIES_AND_TRANSFORMS.md)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-CAL-0103; MAT-NUM-0102; MAT-NUM-0103; MAT-NUM-0105; MAT-SER-0101; MAT-SER-0102; MAT-SER-0103; MAT-SER-0104; MAT-TRN-0101; MAT-NUM-0106; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
