# MAT-API-0607 — Exact integration, rational reductions and improper integral routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-CAL-0401, MAT-CAL-0309, MAT-CAL-0402, MAT-CAL-0602, MAT-CAL-0603, MAT-CAL-0307, MAT-CAL-0311, MAT-CAL-0503, MAT-CAL-0312. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Indefinite primitive includes source component constants policy, residual integral if partial, verified derivative and method. Rational decomposition output exact factors and powers, not only formatted string. Definite integration separate orientation, endpoint types, convergence and ordinary vs principal-value distinction. Existing integrate route retained.

## Individual operation contracts
### calculus.partial_fraction
- Kernel prerequisites: MAT-CAL-0401.
- Admitted domain: Q.
- Arguments: numerator:Poly,denominator:Poly,source:E optional.
- Payload: polynomial_part:Poly,terms:[{numerator:Poly,factor:Poly,power:N}],conditions.
- Exact or independently derived acceptance key: 1/[(x−1)^2(x+1)] coefficients−1/4,1/2,1/4.
- Negative/adversarial cases: lost repeated pole.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.hermite_reduce
- Kernel prerequisites: MAT-CAL-0309.
- Admitted domain: Q.
- Arguments: numerator:Poly,denominator:Poly.
- Payload: rational_part, square_free_residual,identity_proof.
- Exact or independently derived acceptance key: 1/(x²+1)^2 -> derivative x/(2(x²+1))+residual1/(2(x²+1)).
- Negative/adversarial cases: residual denominator not square-free.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.integrate_rational
- Kernel prerequisites: MAT-CAL-0402, MAT-CAL-0602, MAT-CAL-0603.
- Admitted domain: R.
- Arguments: source:E,variable:S.
- Payload: primitive:ExprResult-or-LogTrace,residual?,component_constants.
- Exact or independently derived acceptance key: 1/(x²+1) ->atan x.
- Negative/adversarial cases: formal LogTrace not global real function.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.integrate_trig_powers
- Kernel prerequisites: MAT-CAL-0307.
- Admitted domain: R.
- Arguments: sin_power:N,cos_power:N,variable:S.
- Payload: primitive:ExprResult.
- Exact or independently derived acceptance key: sin²x ->x/2−sin2x/4.
- Negative/adversarial cases: negative power not this slice.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.integrate_improper
- Kernel prerequisites: MAT-CAL-0311, MAT-CAL-0503.
- Admitted domain: R.
- Arguments: source:E,variable:S,lower:Endpoint,upper:Endpoint.
- Payload: convergence:convergent|divergent|unknown,value?,one_sided_evidence.
- Exact or independently derived acceptance key: 1/x on[-1,1] divergent ordinary.
- Negative/adversarial cases: PV0 not ordinary value.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### calculus.area_volume_arc
- Kernel prerequisites: MAT-CAL-0312.
- Admitted domain: R.
- Arguments: kind:area|disk_volume|arc_length,source:E,second:E optional,variable:S,interval:Interval.
- Payload: value:ExprResult-or-enclosure,partition.
- Exact or independently derived acceptance key: x and x² on[0,1] area1/6.
- Negative/adversarial cases: signed area or crossing axis unproved.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0607.rs (proposed path)
- crates/python/tests/mat_api_0607.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2029, MAT-API-2030, MAT-API-2031, MAT-API-2032, MAT-API-2033, MAT-API-2034. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
