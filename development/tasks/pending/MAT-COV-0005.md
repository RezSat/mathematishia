# MAT-COV-0005 — Trigonometry: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/E.json`; no engine edits.

## Objective and mandatory audit approach
Audit exact-angle tables, principal inverse ranges, pole guards, hyperbolic domains, parameter families and interval clipping. Require complete family proof and no approximate angle deduplication; distinguish triangle data ambiguity and unit conversion.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Exact angles.
- Trigonometric identities.
- Trigonometric simplification.
- Inverse trigonometric functions.
- Hyperbolic functions.
- Inverse hyperbolic functions.
- Periodic solution families.
- Restricted-interval solutions.
- Triangle solving.
- Degree and radian conversions.
- Trigonometric proofs.

## Existing research (reuse rather than repeat)
- [07_TRIGONOMETRY.md](../../research/07_TRIGONOMETRY.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-CAL-0103; MAT-NUM-0102; MAT-NUM-0103; MAT-SER-0104; MAT-TRN-0101; MAT-IO-0101; MAT-TRI-0101; MAT-ADV-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
