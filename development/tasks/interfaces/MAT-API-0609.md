# MAT-API-0609 — Sequences, formal series, convergence and generating functions

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-SER-0501, MAT-SER-0301, MAT-SER-0302, MAT-SER-0303, MAT-SER-0304, MAT-SER-0601, MAT-SER-0602. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Use explicit index start, inclusive bounds, formal series precision and analytic convergence status independent. Never turn finite prefix into infinite convergence. Existing sequence legacy preserved.

## Individual operation contracts
### sequence.recurrence_nth
- Kernel prerequisites: MAT-SER-0501.
- Admitted domain: Q.
- Arguments: coefficients:Vec,initial:Vec,index:N.
- Payload: value:Q,powering_certificate.
- Exact or independently derived acceptance key: Fibonacci n10=55.
- Negative/adversarial cases: negative index, wrong initial length.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### series.polynomial_sum
- Kernel prerequisites: MAT-SER-0301.
- Admitted domain: Q.
- Arguments: summand:Poly,lower:Z,upper:Z.
- Payload: value:Q,antidifference:Poly.
- Exact or independently derived acceptance key: sum k² 1..3=14.
- Negative/adversarial cases: off-by-one.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### series.formal_operation
- Kernel prerequisites: MAT-SER-0302.
- Admitted domain: Q.
- Arguments: left:Vec,right:Vec optional,order:N,operator:add|multiply|inverse|compose|differentiate|integrate.
- Payload: coefficients:Vec,guaranteed_order:N,formal:true.
- Exact or independently derived acceptance key: (1−x)^−1 first4 coeff1.
- Negative/adversarial cases: zero constant inverse, composition invalid.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### series.convergence
- Kernel prerequisites: MAT-SER-0303.
- Admitted domain: R.
- Arguments: family:geometric|p_series|alternating_p,parameter:Q,N optional.
- Payload: classification,tail_enclosure?,proof.
- Exact or independently derived acceptance key: p2 tail after10 [1/11,1/10].
- Negative/adversarial cases: ratio inconclusive not divergent.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### series.generating_function
- Kernel prerequisites: MAT-SER-0304.
- Admitted domain: Q.
- Arguments: coefficients:Vec,initial:Vec,kind:ordinary|unilateral_z.
- Payload: numerator:Poly,denominator:Poly,formal_or_ROC.
- Exact or independently derived acceptance key: Fib z/(1−z−z²).
- Negative/adversarial cases: formal ROC claimed.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### series.gosper
- Kernel prerequisites: MAT-SER-0601, MAT-SER-0602.
- Admitted domain: Q.
- Arguments: ratio_numerator:Poly,ratio_denominator:Poly.
- Payload: normal_form,certificate_R?,status.
- Exact or independently derived acceptance key: ratio k/(k−1) c=k−1.
- Negative/adversarial cases: failed bound search not non-summable.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0609.rs (proposed path)
- crates/python/tests/mat_api_0609.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2041, MAT-API-2042, MAT-API-2043, MAT-API-2044, MAT-API-2045, MAT-API-2046. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
