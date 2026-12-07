# MAT-COV-0006 — Single-variable calculus: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/F.json`; no engine edits.

## Objective and mandatory audit approach
Inventory each derivative/integral strategy and teaching exposure; check source restrictions, one-sided neighborhoods, antiderivative equivalence on each component, improper endpoint convergence and verified error estimates. Separate Hermite and general elementary decision procedures.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Limits.
- One-sided limits.
- Infinite limits.
- Indeterminate forms.
- Continuity.
- Differentiation.
- Higher derivatives.
- Implicit differentiation.
- Logarithmic differentiation.
- Parametric differentiation.
- Piecewise differentiation.
- Derivative applications.
- Optimization.
- Curve analysis.
- Indefinite integration.
- Definite integration.
- Substitution.
- Integration by parts.
- Partial fraction integration.
- Trigonometric integration.
- Trigonometric substitutions.
- Reduction formulas.
- Rational integration algorithms.
- Hermite reduction.
- Risch-style integration where mathematically and architecturally appropriate.
- Improper integrals.
- Numerical integration.
- Integral applications.
- Arc length.
- Areas.
- Volumes.

## Existing research (reuse rather than repeat)
- [08_CALCULUS.md](../../research/08_CALCULUS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-CAL-0101; MAT-CAL-0102; MAT-CAL-0103; MAT-NUM-0102; MAT-NUM-0103; MAT-NUM-0105; MAT-SER-0104; MAT-TRN-0101; MAT-IO-0101; MAT-EDU-0101; MAT-VIS-0101; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
