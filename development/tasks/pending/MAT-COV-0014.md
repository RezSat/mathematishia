# MAT-COV-0014 — Applied mathematics: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/N.json`; no engine edits.

## Objective and mandatory audit approach
Identify exact input contracts for time/cash-flow sign, compounding periods, dimension vectors, mechanics models and LP feasibility/duality; do not assume free-form word-problem correctness. Require independent exact examples and explicitly reject unsupported assumptions.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Financial mathematics.
- Compound interest.
- Annuities.
- Loan calculations.
- Actuarial mathematics.
- Mechanics.
- Kinematics.
- Forces.
- Energy.
- Dimensional analysis.
- Optimization.
- Operations research.
- Structured mathematical word problems.
- Unit-aware computation.

## Existing research (reuse rather than repeat)
- [16_APPLIED_MATHEMATICS.md](../../research/16_APPLIED_MATHEMATICS.md)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-NUM-0105; MAT-APP-0101; MAT-APP-0102; MAT-APP-0103; MAT-OPT-0101; MAT-NUM-0106; MAT-IO-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
