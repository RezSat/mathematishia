# MAT-COV-0004 — Equations and inequalities: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/D.json`; no engine edits.

## Objective and mandatory audit approach
Inventory solution-set outcomes for each equation class and original source domain; separate sound candidates from exhaustive sets. Test extraneous roots, identically zero and inconsistent relations, repeated roots, branch restrictions and certified isolation.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Linear equations.
- Quadratic equations.
- Higher-degree polynomial equations.
- Rational equations.
- Radical equations.
- Absolute-value equations.
- Exponential equations.
- Logarithmic equations.
- Trigonometric equations.
- Transcendental equations.
- Systems of equations.
- Nonlinear systems.
- Parametric equations.
- Diophantine equations.
- Complex-domain equations.
- Linear and nonlinear inequalities.
- Polynomial and rational inequalities.
- Compound inequalities.
- Systems of inequalities.
- Interval and set solutions.
- Complete and partial solution sets.
- Extraneous root detection.
- Certified root isolation.

## Existing research (reuse rather than repeat)
- [04_MATHEMATICAL_FOUNDATIONS.md](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- [06_EQUATION_SOLVING.md](../../research/06_EQUATION_SOLVING.md)
- [07_TRIGONOMETRY.md](../../research/07_TRIGONOMETRY.md)
- [11_DIFFERENTIAL_EQUATIONS.md](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [31_FACTORING_GROEBNER_AND_ELIMINATION.md](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-NTH-0101; MAT-NTH-0102; MAT-NUM-0104; MAT-ODE-0101; MAT-DIS-0101; MAT-DIS-0102; MAT-DIS-0103; MAT-IO-0101; MAT-EDU-0102; MAT-VIS-0101; MAT-SOL-0101; MAT-TRI-0101; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
