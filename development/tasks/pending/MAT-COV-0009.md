# MAT-COV-0009 — Differential equations: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/I.json`; no engine edits.

## Objective and mandatory audit approach
Classify ODEs by exact admissible coefficient domain and method; require substitution into original ODE, initial/boundary conditions, solution family completeness and singular points. Numerical IVP needs separate error guarantee; PDE research remains bounded.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Separable differential equations.
- First-order linear equations.
- Exact differential equations.
- Bernoulli equations.
- Homogeneous equations.
- Higher-order linear ODEs.
- Constant-coefficient methods.
- Variation of parameters.
- Undetermined coefficients.
- Initial-value problems.
- Boundary-value problems.
- Systems of differential equations.
- Series solutions.
- Numerical ODE methods.
- Appropriate PDE methods and explicitly bounded future extensions.

## Existing research (reuse rather than repeat)
- [11_DIFFERENTIAL_EQUATIONS.md](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- [29_DOMAIN_LOGIC_AND_PROVENANCE.md](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [33_CERTIFIED_NUMERICAL_ANALYSIS.md](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-NUM-0105; MAT-ODE-0101; MAT-IO-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
