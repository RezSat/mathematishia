# MAT-COV-0016 — Educational mathematics: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/P.json`; no engine edits.

## Objective and mandatory audit approach
Reconcile checked step schemas, method-selection limits, source binding and projection. Distinguish local rule proof from complete solutions. Independent keys, forged-step/guard tests, reproducible practice seeds, multiple methods with distinct evidence, no invented hint validity.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Verified step-by-step solutions.
- Rule explanations.
- Multiple genuine solution methods.
- Method selection.
- Intermediate calculations.
- Mathematical justifications.
- Conditional steps.
- Domain restrictions.
- Common student mistakes.
- Error detection.
- Hints.
- Answer checking.
- Equivalent answer recognition.
- Practice questions.
- Difficulty classification.
- Worksheet generation.
- Reproducible problem generation.

## Existing research (reuse rather than repeat)
- [06_EQUATION_SOLVING.md](../../research/06_EQUATION_SOLVING.md)
- [07_TRIGONOMETRY.md](../../research/07_TRIGONOMETRY.md)
- [08_CALCULUS.md](../../research/08_CALCULUS.md)
- [18_TEACHING_AND_PROOFS.md](../../research/18_TEACHING_AND_PROOFS.md)
- [19_INPUT_OUTPUT_SYSTEMS.md](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-GEO-0101; MAT-IO-0101; MAT-EDU-0101; MAT-EDU-0102; MAT-TRI-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
