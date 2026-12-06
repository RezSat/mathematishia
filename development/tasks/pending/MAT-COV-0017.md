# MAT-COV-0017 — Mathematical input and output: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/Q.json`; no engine edits.

## Objective and mandatory audit approach
Inventory CLI/Python and parser/wire modes; distinguish precedence/implicit multiplication and unsupported ambiguous forms. Preserve parse error spans, round-trip typed exact values, version compatibility; separately research LaTeX/MathML and image adapter without assuming interpretation is trusted.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Mathematical expression parsing.
- Natural mathematical notation.
- Implicit multiplication.
- LaTeX parsing.
- Unicode mathematical notation.
- Structured requests.
- Equation systems.
- Matrix notation.
- Set notation.
- Ambiguity detection.
- Mathematical formatting.
- LaTeX rendering.
- MathML.
- Structured machine-readable results.
- Natural-language mathematical problem interpretation.
- Mathematical image input as a separately validated adapter where appropriate.

## Existing research (reuse rather than repeat)
- [04_MATHEMATICAL_FOUNDATIONS.md](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- [19_INPUT_OUTPUT_SYSTEMS.md](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-GEO-0101; MAT-IO-0101; MAT-TRI-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
