# MAT-COV-0019 — Public interfaces and infrastructure: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/S.json`; no engine edits.

## Objective and mandatory audit approach
Inventory five crate interfaces, API stability, distribution and CI platforms. Separate native kernel from optional service/WASM/UI adapter; examine dependency licenses, resource limits, accessibility and secret isolation. Require exact-head public parity and independent compatibility tests.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Rust library.
- CLI.
- Python bindings.
- Stable public APIs.
- WebAssembly feasibility.
- Web service interfaces.
- Mathematical web application.
- Interactive mathematical input.
- Documentation.
- Examples.
- Package distribution.
- Platform compatibility.
- Security.
- Performance.
- Accessibility.
- Release engineering.

## Existing research (reuse rather than repeat)
- [18_TEACHING_AND_PROOFS.md](../../research/18_TEACHING_AND_PROOFS.md)
- [19_INPUT_OUTPUT_SYSTEMS.md](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-SEM-0101; MAT-GEO-0101; MAT-IO-0101; MAT-EDU-0101; MAT-EDU-0102

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
