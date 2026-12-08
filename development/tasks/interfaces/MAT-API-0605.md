# MAT-API-0605 — Trigonometric families, inverse angles and triangle routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-TRI-0302, MAT-TRI-0301, MAT-TRI-0304, MAT-TRI-0601, MAT-GEO-0301. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Period family {offset:ExprResult,period:ExprResult,integer_parameter:S,conditions} explicit real units radians; degree input exact rational, no implicit degrees. Families may have conditional interval membership if inverse comparison unresolved. Separate exact special angle and enclosure, reuse trig/trigzeros legacy.

## Individual operation contracts
### trig.angle_convert
- Kernel prerequisites: MAT-TRI-0302.
- Admitted domain: R.
- Arguments: degrees:Q.
- Payload: pi_coefficient:Q.
- Exact or independently derived acceptance key: 90 ->1/2.
- Negative/adversarial cases: float string ambiguity.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### trig.identity_check
- Kernel prerequisites: MAT-TRI-0301.
- Admitted domain: R.
- Arguments: left:E,right:E,angle_variable:S.
- Payload: truth:proved|disproved|unknown,conditions,witness?.
- Exact or independently derived acceptance key: sin²x+cos²x=1 proved.
- Negative/adversarial cases: tan cos identity domain lost.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### trig.periodic_solve
- Kernel prerequisites: MAT-TRI-0304.
- Admitted domain: R.
- Arguments: equation:E,variable:S.
- Payload: families,exclusions,complete/partial.
- Exact or independently derived acceptance key: sin x=0 ->kπ.
- Negative/adversarial cases: omitted odd π branch.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### trig.restrict_periodic
- Kernel prerequisites: MAT-TRI-0302, MAT-TRI-0601.
- Admitted domain: R.
- Arguments: family,lower:Endpoint,upper:Endpoint,closure.
- Payload: finite values or conditional membership.
- Exact or independently derived acceptance key: kπ in(0,2π] ->π,2π.
- Negative/adversarial cases: strict endpoint included, cap.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### trig.inverse_enclose
- Kernel prerequisites: MAT-TRI-0601.
- Admitted domain: R.
- Arguments: function:asin|acos|atan|atan2,x:Q,y:Q optional,width:Q.
- Payload: enclosure:Interval,branch,exact_symbolic?.
- Exact or independently derived acceptance key: atan2(1,−1) ->3π/4 enclosure.
- Negative/adversarial cases: origin undefined, asin2.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### geometry.triangle_sss
- Kernel prerequisites: MAT-GEO-0301, MAT-TRI-0601.
- Admitted domain: R.
- Arguments: a:Q,b:Q,c:Q,angle_width:Q optional.
- Payload: area:Root-or-Q,cosines:[Root-or-Q],angles optional enclosures.
- Exact or independently derived acceptance key: 3,4,5 area6, angle opposite5 right.
- Negative/adversarial cases: degenerate 1,1,2.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0605.rs (proposed path)
- crates/python/tests/mat_api_0605.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2018, MAT-API-2019, MAT-API-2020, MAT-API-2021, MAT-API-2022, MAT-API-2023. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
