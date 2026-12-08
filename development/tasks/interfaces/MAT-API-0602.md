# MAT-API-0602 — Exact algebraic roots and embedded field operation routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ALG-0202, MAT-ALG-0301, MAT-ALG-0206, MAT-ALG-0212, MAT-ALG-0605, MAT-ALG-0401, MAT-ALG-0601. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Use root witness data not float or rendered radicals. Verify every imported witness via defining polynomial/isolation/field certificate; no caller-supplied verified flag. Preserve rational-vs-algebraic exact identity and distinguish complex rectangle count from arbitrary ordering. Expose only bounded admitted arithmetic; field context includes modulus/embedding. Reuse legacy algebraic_roots, extension_value/operation and rootsfield where compatible, do not change them.

## Individual operation contracts
### algebraic.real_compare
- Kernel prerequisites: MAT-ALG-0202, MAT-ALG-0301.
- Admitted domain: R.
- Arguments: left:Root, right:Root.
- Payload: comparison:less|equal|greater, proof.
- Exact or independently derived acceptance key: positive sqrt2 compared sqrt3 less.
- Negative/adversarial cases: wrong conjugate, overlapping intervals without identity proof.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### algebraic.real_add
- Kernel prerequisites: MAT-ALG-0206.
- Admitted domain: R.
- Arguments: left:Root,right:Root.
- Payload: selected:Root, source embedding proof.
- Exact or independently derived acceptance key: sqrt2+sqrt3 root t⁴−10t²+1 in (3,4).
- Negative/adversarial cases: spurious conjugate.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### algebraic.real_multiply
- Kernel prerequisites: MAT-ALG-0212.
- Admitted domain: R.
- Arguments: left:Root,right:Root.
- Payload: selected:Root.
- Exact or independently derived acceptance key: sqrt2*sqrt8=4.
- Negative/adversarial cases: unverified selected root.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### algebraic.primitive_embedding
- Kernel prerequisites: MAT-ALG-0605.
- Admitted domain: R.
- Arguments: left:Root,right:Root.
- Payload: minpoly:Poly, selected:Root, left_map:Poly,right_map:Poly.
- Exact or independently derived acceptance key: sqrt2+sqrt3 maps (t³−9t)/2,(11t−t³)/2.
- Negative/adversarial cases: wrong root field, cap.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### polynomial.complex_isolate
- Kernel prerequisites: MAT-ALG-0401, MAT-ALG-0601.
- Admitted domain: C.
- Arguments: coefficients:[Cq], width:Q.
- Payload: rectangles:[{re:Interval,im:Interval,count:N,multiplicity:N}], unresolved, completeness.
- Exact or independently derived acceptance key: z²+1 two boxes containing ±i.
- Negative/adversarial cases: boundary root, incomplete search not complete.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0602.rs (proposed path)
- crates/python/tests/mat_api_0602.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2001, MAT-API-2002, MAT-API-2003, MAT-API-2004, MAT-API-2005. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
