# MAT-COV-0013 — Advanced mathematics: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/M.json`; no engine edits.

## Objective and mandatory audit approach
Inventory finite field/group/ring, integer equation and graph methods; require prime/nonunit checks, group axioms, graph witness and optimality certificates. Complex residues require pole order and analytic hypotheses; contour methods remain separate research.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Number theory.
- Abstract algebra.
- Groups.
- Rings.
- Fields.
- Finite fields.
- Algebraic structures.
- Discrete mathematics.
- Graph theory.
- Mathematical logic.
- Complex analysis.
- Residues.
- Contour integration.
- Selected advanced mathematical algorithms justified by research.

## Existing research (reuse rather than repeat)
- [05_SYMBOLIC_ALGEBRA.md](../../research/05_SYMBOLIC_ALGEBRA.md)
- [15_ADVANCED_MATHEMATICS.md](../../research/15_ADVANCED_MATHEMATICS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [31_FACTORING_GROEBNER_AND_ELIMINATION.md](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-ALG-0101; MAT-ALG-0102; MAT-NTH-0101; MAT-NTH-0102; MAT-SER-0104; MAT-TRN-0101; MAT-STA-0101; MAT-DIS-0101; MAT-DIS-0102; MAT-DIS-0103; MAT-SOL-0101; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
