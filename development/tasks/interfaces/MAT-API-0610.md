# MAT-API-0610 — Transforms and special-function routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-TRN-0301, MAT-TRN-0501, MAT-TRN-0401, MAT-TRN-0101, MAT-TRN-0502, MAT-TRN-0302, MAT-TRN-0402, MAT-TRN-0601, MAT-TRN-0602. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Require transform convention and region of convergence, support and normalization. Formal transform separate from analytic value. Special functions exact known values vs certified numerical enclosure.

## Individual operation contracts
### transform.fourier_coefficients
- Kernel prerequisites: MAT-TRN-0301, MAT-TRN-0501.
- Admitted domain: R.
- Arguments: period:pi_multiple,expression:E,variable:S,max_frequency:N.
- Payload: a0:ExprResult,cos_coeffs:[ExprResult],sin_coeffs:[ExprResult],normalization.
- Exact or independently derived acceptance key: 3+2cos x−sin2x a0=6,a1=2,b2=−1.
- Negative/adversarial cases: a0/2 convention lost.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### transform.fourier_exponential
- Kernel prerequisites: MAT-TRN-0401.
- Admitted domain: C.
- Arguments: decay:Q,power:N,omega:Q.
- Payload: value:Cq,convention,absolute_integrability.
- Exact or independently derived acceptance key: a2,ω1,n0 ->(2−i)/5.
- Negative/adversarial cases: negative decay.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### transform.laplace
- Kernel prerequisites: MAT-TRN-0101, MAT-TRN-0502.
- Admitted domain: C.
- Arguments: kind:polynomial_exp|exp_sin|exp_cos,rate:Q,frequency:Q optional,power:N,polynomial:Poly optional.
- Payload: rational_function_in_s,ROC.
- Exact or independently derived acceptance key: cos2t ->s/(s²+4),Re s>0.
- Negative/adversarial cases: ROC omitted.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### transform.inverse_laplace
- Kernel prerequisites: MAT-TRN-0302.
- Admitted domain: R.
- Arguments: numerator:Poly,denominator:Poly.
- Payload: expression:ExprResult,support,ROC.
- Exact or independently derived acceptance key: 1/(s−2)^3 ->t²e^(2t)/2.
- Negative/adversarial cases: polynomial part as ordinary function.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### special.gamma_beta
- Kernel prerequisites: MAT-TRN-0402, MAT-TRN-0601.
- Admitted domain: R.
- Arguments: function:gamma|beta,a:Q,b:Q optional,width:Q.
- Payload: exact symbolic or enclosure,positive_domain.
- Exact or independently derived acceptance key: Γ3/2=sqrtπ/2; B(1/2,1/2)=π.
- Negative/adversarial cases: pole or width not attained.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### special.regularized_incomplete
- Kernel prerequisites: MAT-TRN-0602.
- Admitted domain: R.
- Arguments: function:beta|gamma_lower|gamma_upper,a:Q,b:Q optional,x:Q,width:Q,tail_relative:B optional.
- Payload: enclosure:Interval,accuracy.
- Exact or independently derived acceptance key: I_1/4(1,2)=7/16.
- Negative/adversarial cases: domain and normalization error.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0610.rs (proposed path)
- crates/python/tests/mat_api_0610.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2047, MAT-API-2048, MAT-API-2049, MAT-API-2050, MAT-API-2051, MAT-API-2052. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
