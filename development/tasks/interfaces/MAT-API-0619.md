# MAT-API-0619 — Certified numerical precision, functions, roots and quadrature routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-NUM-0701, MAT-NUM-0501, MAT-NUM-0601, MAT-NUM-0602, MAT-NUM-0305, MAT-NUM-0106, MAT-NUM-0304, MAT-NUM-0306, MAT-NUM-0703, MAT-LIN-0702, MAT-NUM-0308. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Exact source inputs and requested precision are not achieved accuracy; response includes interval endpoints, error target and actual width, domain flags. Approximate-estimate separate from certified. No arbitrary native f64 conversion.

## Individual operation contracts
### numeric.round_dyadic
- Kernel prerequisites: MAT-NUM-0701.
- Admitted domain: Q.
- Arguments: value:Q,precision_bits:N,mode:down|up|nearest_even.
- Payload: mantissa:Z,exponent:Z,error_bound:Q.
- Exact or independently derived acceptance key: p3 9/8 nearest1.
- Negative/adversarial cases: tie wrong, exponent cap.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### numeric.elementary_enclose
- Kernel prerequisites: MAT-NUM-0501, MAT-NUM-0601, MAT-NUM-0602.
- Admitted domain: R|C.
- Arguments: function or source:E,variables:[S],box:Box optional,complex:Cq optional,width:Q.
- Payload: enclosure:Interval-or-complex-box,domain_status,accuracy.
- Exact or independently derived acceptance key: sqrt(3+4i) encloses2+i; log1 exact0.
- Negative/adversarial cases: branch cut crossing, zero log.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### numeric.root_refine
- Kernel prerequisites: MAT-NUM-0305.
- Admitted domain: R.
- Arguments: polynomial:Poly,interval:Interval,width:Q.
- Payload: enclosure,existence,uniqueness,complete_scope.
- Exact or independently derived acceptance key: x²−2 [1,2] unique.
- Negative/adversarial cases: narrow interval no existence.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### numeric.interpolate
- Kernel prerequisites: MAT-NUM-0106.
- Admitted domain: Q.
- Arguments: nodes:Vec,values:Vec.
- Payload: polynomial:Poly,identity.
- Exact or independently derived acceptance key: (0,1),(1,2),(2,5) ->x²+1.
- Negative/adversarial cases: duplicate node conflicting.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### numeric.derivative_enclose
- Kernel prerequisites: MAT-NUM-0304.
- Admitted domain: R.
- Arguments: source:E,variable:S,at:Q,step:Q,width:Q.
- Payload: enclosure,error theorem,actual_step.
- Exact or independently derived acceptance key: x³ at1,h.1 [3,151/50].
- Negative/adversarial cases: missing truncation bound.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### numeric.integrate_enclose
- Kernel prerequisites: MAT-NUM-0306, MAT-NUM-0703.
- Admitted domain: R.
- Arguments: source:E,variable:S,interval:Interval,width:Q,method:range|taylor.
- Payload: enclosure,partition,actual_width.
- Exact or independently derived acceptance key: ∫x²0..1 contains1/3.
- Negative/adversarial cases: pole or non-smooth derivative.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### numeric.linear_solve_iterative
- Kernel prerequisites: MAT-LIN-0702, MAT-NUM-0308.
- Admitted domain: Q|R.
- Arguments: A:Mat,b:Vec,initial:Vec,accuracy:Q.
- Payload: solution or enclosure, residual,condition/error.
- Exact or independently derived acceptance key: diag(2,3),b(2,3) ->(1,1).
- Negative/adversarial cases: small residual false accuracy.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0619.rs (proposed path)
- crates/python/tests/mat_api_0619.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2096, MAT-API-2097, MAT-API-2098, MAT-API-2099, MAT-API-2100, MAT-API-2101, MAT-API-2102. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
