# MAT-COV-0003 — Symbolic algebra: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/C.json`; no engine edits.

## Objective and mandatory audit approach
Reconcile kernel polynomial and finite-field routines, multivariate term orders, factor completeness, rational definedness and Gröbner certificates. For each gap, specify coefficient ring, unit normalization, termination and proof of recomposition or ideal membership.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Expression simplification.
- Expansion.
- Factoring.
- Rational expressions.
- Polynomial arithmetic.
- Multivariate polynomials.
- Polynomial factorization.
- Polynomial division.
- Partial fractions.
- Algebraic extensions.
- Algebraic identities.
- Radical simplification.
- Exponential and logarithmic simplification.
- Conditional rewriting.
- Gröbner bases.
- Resultants.
- Elimination.
- Symbolic equation transformations.
- Piecewise expressions.

## Existing research (reuse rather than repeat)
- [04_MATHEMATICAL_FOUNDATIONS.md](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- [05_SYMBOLIC_ALGEBRA.md](../../research/05_SYMBOLIC_ALGEBRA.md)
- [08_CALCULUS.md](../../research/08_CALCULUS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [31_FACTORING_GROEBNER_AND_ELIMINATION.md](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-CAL-0101; MAT-CAL-0102; MAT-CAL-0103; MAT-ALG-0101; MAT-ALG-0102; MAT-IO-0101; MAT-EDU-0101; MAT-SOL-0101; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
