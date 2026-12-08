# MAT-API-0606 — Calculus limit, derivative, continuity and extrema routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-CAL-0301, MAT-CAL-0302, MAT-CAL-0303, MAT-CAL-0304, MAT-CAL-0305. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Limit payload tagged finite exact/positive_infinity/negative_infinity/nonexistent/unknown, explicit approach side and source restrictions. Derivative result definedness/differentiability distinct. Extrema output all exact ties or explicit partial; retain endpoints and source interval. Existing limit/diffexpr/diffreal preserved.

## Individual operation contracts
### calculus.limit_extended
- Kernel prerequisites: MAT-CAL-0301, MAT-CAL-0302.
- Admitted domain: R.
- Arguments: source:E,variable:S,point:Endpoint,direction:left|right|two_sided.
- Payload: limit tag,value?,one_sided?,proof.
- Exact or independently derived acceptance key: sin x/x→1 at0; x³/(−x²)→−∞ at+∞.
- Negative/adversarial cases: unknown jet not zero.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.derivative_order
- Kernel prerequisites: MAT-CAL-0303.
- Admitted domain: R.
- Arguments: source:E,variable:S,order:N.
- Payload: expression:ExprResult,rule_evidence.
- Exact or independently derived acceptance key: d³ x^5=60x².
- Negative/adversarial cases: guard lost for ln.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.implicit_derivative
- Kernel prerequisites: MAT-CAL-0303.
- Admitted domain: R.
- Arguments: equation:E,independent:S,dependent:S.
- Payload: expression:ExprResult,regularity_guard.
- Exact or independently derived acceptance key: circle x²+y²=1 ->−x/y,y≠0.
- Negative/adversarial cases: singular treated graph.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.piecewise_differentiability
- Kernel prerequisites: MAT-CAL-0304.
- Admitted domain: R.
- Arguments: branches:[{interval,poly:Poly}],point:Q.
- Payload: continuity,left/right derivatives,derivative?.
- Exact or independently derived acceptance key: |x| continuous nondifferentiable0.
- Negative/adversarial cases: jump branch derivatives equal but discontinuous.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.extrema_closed
- Kernel prerequisites: MAT-CAL-0305.
- Admitted domain: R.
- Arguments: source:E,variable:S,interval:Interval.
- Payload: min/max values and all locations,critical points,monotone cells.
- Exact or independently derived acceptance key: x² on[-1,2] min0 max4 at2.
- Negative/adversarial cases: pole within interval, missed tie.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0606.rs (proposed path)
- crates/python/tests/mat_api_0606.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2024, MAT-API-2025, MAT-API-2026, MAT-API-2027, MAT-API-2028. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
