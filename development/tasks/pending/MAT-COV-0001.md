# MAT-COV-0001 — Mathematical foundations: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/A.json`; no engine edits.

## Objective and mandatory audit approach
Audit canonical scalar/Expr representation, domain guards, algebraic embedding and exact-vs-approximate boundary. Distinguish internal types from verified public routes; test zero denominators, incompatible domains, bound variables, contradictory assumptions, and budget exhaustion.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Arbitrary-precision integers.
- Rational arithmetic.
- Real and complex numbers.
- Algebraic numbers.
- Transcendental constants.
- Exact and approximate arithmetic.
- Interval arithmetic.
- Arbitrary-precision numerical computation.
- Expression representation.
- Mathematical sets.
- Relations.
- Functions.
- Assumptions.
- Domains.
- Definedness.
- Mathematical logic.
- Canonicalization.
- Substitution.
- Equivalence.
- Mathematical verification.
- Resource-bounded computation.

## Existing research (reuse rather than repeat)
- [04_MATHEMATICAL_FOUNDATIONS.md](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- [06_EQUATION_SOLVING.md](../../research/06_EQUATION_SOLVING.md)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-NUM-0101; MAT-NUM-0102; MAT-IO-0101; MAT-EDU-0102; MAT-SOL-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
