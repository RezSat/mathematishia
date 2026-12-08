# MAT-API-2106 — education.solution_methods: native Rust, CLI and Python parity

v1 | specification_drafted | interfaces | #185 | high risk | medium | priority 78 | source baseline 2671d5a6ff70659cfa9ead17e87272e358b18090.
Mandatory dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-EDU-0302, MAT-EDU-0501, MAT-EDU-0502, MAT-EDU-0701, MAT-EDU-0702. Family integration: MAT-API-0620 (not a prerequisite for this individual route). Owner assigns one task at a time. Do not implement kernel mathematics here.

## Operation contract
Stable proposed ID: `education.solution_methods`. Domain: R|Q.
Request arguments: source:E,requested_methods:[S] optional,max_steps:N.
Checked result payload: verified_result,methods:[{id,steps,trace_status}],selection_reason.
Required kernel capability: MAT-EDU-0302, MAT-EDU-0501, MAT-EDU-0502, MAT-EDU-0701, MAT-EDU-0702. Locate actual integrated API and checked result constructors in pinned source; record exact signatures and paths before admission. If prerequisite unresolved, stop and report, not approximate substitute.

## Independent implementation steps
1. Resolve every argument/result type in the reviewed [operation wire](../../contracts/operation-wire-draft.md); define operation-specific typed enum/struct and strict schema, explicit required/optional fields and domain. Add checked parsing before any kernel allocation, including canonical integer/rational strings, size and dimension checks, unknown/duplicate fields and proof-witness admission. Do not reinterpret an unadmitted domain.
2. Add only this stable ID to the shared reviewed Rust registry. Decode once, invoke the verified kernel operation with one cumulative EvaluationContext, encode its actual checked payload. Preserve original guards, exact/conditional/partial/empty/undefined/unsupported/invalid/resource/verification failure statuses and achieved numerical precision. No mathematical calculation, inference of proof, or fallback solver in transport; untrusted certificate never accepted as verified.
3. Exercise the same request through native Rust typed adapter, shared CLI `mathematishia operation --json` stdin and Python `operation_json` extension. Preserve legacy API/exit/error contracts; if ID already exists verify compatibility rather than duplicate. Proposed files below are optional organization to reconcile with actual shared module before edits.
4. Document only actual admitted scope, exact sample and refusal, and verify installed CLI and wheel. Do not advertise other family members. Family integration MAT-API-0620 checks children later; no need to wait for other kernels.

## Acceptance cases (derived keys, not executed)
Positive mathematical fixture: quadratic roots2,3 factoring/formula both
Negative and adversarial fixture: invented method or forged step
For every key instantiate canonical exact request, compare complete semantic response fields across Rust/CLI/Python. Add at least one independent unseen mathematical case from kernel review, wrong domain, malformed/unknown version/field, duplicate key, oversized scalar/shape/output, forged evidence and explicit resource refusal. Verify enclosures contain independently established value with actual width; nonunique witnesses compared mathematically, not prose. For partial results mutate completeness and unresolved components; reject invalid promotion. Exact result no float equality. Record actual commands, exit codes, exact-head CI, independent review and post-merge acceptance; file existence not readiness.

## Owned/proposed paths
- crates/kernel/src/problem_result/operations/education_solution_methods.rs (proposed)
- crates/frontend/src/operation/education_solution_methods.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/frontend/src/operation.rs (proposed)
- crates/cli/tests/operation_education_solution_methods.rs (proposed)
- crates/python/tests/test_operation_education_solution_methods.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)
Shared files reconciled by owner; no edits to other operation modules or acceptance policy. Native Rust authority, no runtime external CAS/LLM or unapproved dependency. Review [family scope](./MAT-API-0620.md), [operation catalog](../../contracts/operation-drafts.json) and kernel specs before implementation; original mathematical acceptance mandatory.
