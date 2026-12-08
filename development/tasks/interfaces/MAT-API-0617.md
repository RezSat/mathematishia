# MAT-API-0617 — Applied finance, actuarial, mechanics and dimensional routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-APP-0301, MAT-APP-0401, MAT-APP-0302, MAT-APP-0501, MAT-APP-0102, MAT-APP-0402, MAT-APP-0103, MAT-APP-0303, MAT-APP-0304. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Exact rate per period and timing, currency rounding policy explicit; mathematical model only, not financial advice. Units represented dimension vector and scale/offset, temperature absolute vs delta.

## Individual operation contracts
### finance.loan_schedule
- Kernel prerequisites: MAT-APP-0301.
- Admitted domain: Q.
- Arguments: principal:Q,periodic_rate:Q,periods:N,timing:end.
- Payload: payment:Q,balances:Vec,interest:Vec,principal_parts:Vec.
- Exact or independently derived acceptance key: P100,i.1,n2 payment1210/21.
- Negative/adversarial cases: rate<=−1, currency rounding not exact.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### finance.cashflow_irr
- Kernel prerequisites: MAT-APP-0401.
- Admitted domain: R.
- Arguments: cashflows:Vec,period_convention:S.
- Payload: all_rates:Set,NPV polynomial proof.
- Exact or independently derived acceptance key: −100,230,−132 ->.1,.2.
- Negative/adversarial cases: choose arbitrary single IRR.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### actuarial.contingency
- Kernel prerequisites: MAT-APP-0302, MAT-APP-0501.
- Admitted domain: Q.
- Arguments: life_table:Vec,age_index:N,term:N,interest:Q,benefit:Q,duration:N optional.
- Payload: survival,term_assurance,annuity_due,premium,reserve?,timing.
- Exact or independently derived acceptance key: l100,80,60 i0 B100 P200/9,V1=25/9.
- Negative/adversarial cases: table missing or conditioning0.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### units.convert
- Kernel prerequisites: MAT-APP-0102, MAT-APP-0402.
- Admitted domain: structured.
- Arguments: value:Q,source_unit:S,target_unit:S,kind:absolute|difference|linear.
- Payload: value:Q,dimension,conversion_proof.
- Exact or independently derived acceptance key: 32°F=0°C.
- Negative/adversarial cases: offset on delta.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### mechanics.evaluate
- Kernel prerequisites: MAT-APP-0103, MAT-APP-0303.
- Admitted domain: structured.
- Arguments: kind:force|work|energy|kinematics,typed quantities with unit and vectors.
- Payload: typed quantity,dimension proof,conditions.
- Exact or independently derived acceptance key: m2,a3 force6N.
- Negative/adversarial cases: incompatible dimensions.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### applied.word_problem
- Kernel prerequisites: MAT-APP-0304.
- Admitted domain: structured.
- Arguments: template_id:S,known_fields:typed quantities,unknown:S.
- Payload: equations,solution,provenance.
- Exact or independently derived acceptance key: 2L10%+3L20%=16%.
- Negative/adversarial cases: missing rate or units.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0617.rs (proposed path)
- crates/python/tests/mat_api_0617.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2085, MAT-API-2086, MAT-API-2087, MAT-API-2088, MAT-API-2089, MAT-API-2090. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
