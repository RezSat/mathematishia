# MAT-COV-0002 — Arithmetic and elementary mathematics: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/B.json`; no engine edits.

## Objective and mandatory audit approach
Inventory fraction, decimal and integer operations separately; distinguish syntax lowering from evaluation. Check exact decimal/scientific conversion, modular division/nonunits, roots of negative values, units and percentage conventions. Split unsupported operations into individually testable exact domains.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Fractions.
- Decimals.
- Percentages.
- Ratios and proportions.
- Order of operations.
- Scientific notation.
- Roots and radicals.
- Exponents.
- Logarithms.
- Absolute values.
- Number conversions.
- Units.
- Divisibility.
- Prime factorization.
- Greatest common divisors.
- Least common multiples.
- Modular arithmetic.

## Existing research (reuse rather than repeat)
- [04_MATHEMATICAL_FOUNDATIONS.md](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- [15_ADVANCED_MATHEMATICS.md](../../research/15_ADVANCED_MATHEMATICS.md)
- [16_APPLIED_MATHEMATICS.md](../../research/16_APPLIED_MATHEMATICS.md)
- [19_INPUT_OUTPUT_SYSTEMS.md](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-NTH-0101; MAT-NTH-0102; MAT-STA-0101; MAT-DIS-0101; MAT-DIS-0102; MAT-DIS-0103; MAT-APP-0101; MAT-APP-0102; MAT-APP-0103; MAT-IO-0101; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
