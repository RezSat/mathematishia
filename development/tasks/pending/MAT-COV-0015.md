# MAT-COV-0015 — Numerical computation: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/O.json`; no engine edits.

## Objective and mandatory audit approach
Review directed rounding or exact enclosing rational strategy, convergence/uniqueness and precision budgets. Require enclosures vs point estimates, independent analytic bounds and explicit failure for loss of significance or domain crossings; benchmark without fabricated accuracy.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Root-finding.
- Certified numerical approximations.
- Interpolation.
- Numerical differentiation.
- Numerical integration.
- Numerical linear algebra.
- Numerical optimization.
- Error estimation.
- Convergence criteria.
- Stability analysis.
- Precision control.
- Exact-to-numerical interoperability.

## Existing research (reuse rather than repeat)
- [12_LINEAR_ALGEBRA.md](../../research/12_LINEAR_ALGEBRA.md)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-CAL-0103; MAT-NUM-0101; MAT-NUM-0102; MAT-NUM-0103; MAT-NUM-0104; MAT-NUM-0105; MAT-STA-0104; MAT-OPT-0101; MAT-NUM-0106

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
