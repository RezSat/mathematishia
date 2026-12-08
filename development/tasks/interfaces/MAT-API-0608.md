# MAT-API-0608 — Multivariate calculus and vector field routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-MVC-0301, MAT-MVC-0302, MAT-MVC-0303, MAT-MVC-0304, MAT-MVC-0305. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Explicit variable order, row/column shape and orientation in every result. Coordinates exact rational; use named chart and Jacobian absolute determinant for measures, not for oriented flux. Partial numerical result does not imply theorem satisfied.

## Individual operation contracts
### multivariate.jacobian
- Kernel prerequisites: MAT-MVC-0301.
- Admitted domain: Q.
- Arguments: variables:[S],functions:[MVPoly],at:Vec optional.
- Payload: matrix of MVPoly or Mat, variable_order.
- Exact or independently derived acceptance key: F=(xy,x²+y) at(2,3) [[3,2],[4,1]].
- Negative/adversarial cases: transpose/wrong order.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### multivariate.limit
- Kernel prerequisites: MAT-MVC-0302.
- Admitted domain: R.
- Arguments: numerator:MVPoly,denominator:MVPoly,point:Vec.
- Payload: limit tag,proof or two paths.
- Exact or independently derived acceptance key: xy/(x²+y²) at0 nonexistent.
- Negative/adversarial cases: matching finite paths not proof.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### multivariate.affine_extrema
- Kernel prerequisites: MAT-MVC-0303.
- Admitted domain: Q.
- Arguments: H:Mat,c:Vec,k:Q,A:Mat,b:Vec,kind:min|max.
- Payload: location,value,definiteness,feasibility.
- Exact or independently derived acceptance key: min x²+y² s.t.x+y=2 ->(1,1),2.
- Negative/adversarial cases: indefinite false optimum.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### multivariate.iterated_integral
- Kernel prerequisites: MAT-MVC-0304.
- Admitted domain: Q|R.
- Arguments: integrand:MVPoly,variables:[S],ordered_bounds,chart:rectangular|affine|polar|cylindrical|spherical.
- Payload: exact value or partial,Jacobian,orientation.
- Exact or independently derived acceptance key: xyz over unit cube1/8.
- Negative/adversarial cases: wrong Jacobian.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### vector.calculus
- Kernel prerequisites: MAT-MVC-0305.
- Admitted domain: Q.
- Arguments: field:[MVPoly],variables:[S,S,S],kind:divergence|curl|line_work|flux,parameterization optional.
- Payload: scalar/vector or exact integral,orientation.
- Exact or independently derived acceptance key: F=(-y,x,0) curl(0,0,2).
- Negative/adversarial cases: wrong normal.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### vector.theorem_check
- Kernel prerequisites: MAT-MVC-0305.
- Admitted domain: Q.
- Arguments: field,region:rectangle|box|affine_patch,theorem:green|stokes|divergence,orientation.
- Payload: boundary_integral,interior_integral,verified_equal.
- Exact or independently derived acceptance key: F=(x,y,z) unit box flux3.
- Negative/adversarial cases: missing face.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0608.rs (proposed path)
- crates/python/tests/mat_api_0608.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2035, MAT-API-2036, MAT-API-2037, MAT-API-2038, MAT-API-2039, MAT-API-2040. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
