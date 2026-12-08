# MAT-API-0620 — Verified education and reproducible practice route specifications

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-EDU-0301, MAT-EDU-0302, MAT-EDU-0501, MAT-EDU-0502, MAT-EDU-0701, MAT-EDU-0702, MAT-EDU-0303. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Teaching result not trusted because answer correct. Trace references checked source and per-step evidence; partial trace explicit. Preserve solution v2 routes, additive educational operation contract.

## Individual operation contracts
### education.check_step
- Kernel prerequisites: MAT-EDU-0301.
- Admitted domain: R|Q.
- Arguments: source:E,proposed:E,operation:S,assumptions:[E].
- Payload: valid|invalid|unknown,relation:equivalence|implication,diagnostic,witness?.
- Exact or independently derived acceptance key: x(x−1)=0→x−1=0 loses0.
- Negative/adversarial cases: unproven guard.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### education.solution_methods
- Kernel prerequisites: MAT-EDU-0302, MAT-EDU-0501, MAT-EDU-0502, MAT-EDU-0701, MAT-EDU-0702.
- Admitted domain: R|Q.
- Arguments: source:E,requested_methods:[S] optional,max_steps:N.
- Payload: verified_result,methods:[{id,steps,trace_status}],selection_reason.
- Exact or independently derived acceptance key: quadratic roots2,3 factoring/formula both.
- Negative/adversarial cases: invented method or forged step.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### education.practice_set
- Kernel prerequisites: MAT-EDU-0303.
- Admitted domain: structured.
- Arguments: family:S,seed:Z,generator_version:S,count:N,difficulty_constraints.
- Payload: questions,answer_key separate,seed/version.
- Exact or independently derived acceptance key: same seed same questions.
- Negative/adversarial cases: answer leakage or unverified problem.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### education.hint
- Kernel prerequisites: MAT-EDU-0301.
- Admitted domain: R|Q.
- Arguments: source:E,current_step:E,level:N.
- Payload: checked rule suggestion,conditions,not full answer.
- Exact or independently derived acceptance key: linear isolate term hint.
- Negative/adversarial cases: hint invalid under original guard.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0620.rs (proposed path)
- crates/python/tests/mat_api_0620.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2103, MAT-API-2104, MAT-API-2105, MAT-API-2106. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
