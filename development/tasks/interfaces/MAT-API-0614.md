# MAT-API-0614 — Geometry constructions, predicates and measures routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-GEO-0302, MAT-GEO-0401, MAT-GEO-0303, MAT-GEO-0304, MAT-GEO-0701, MAT-GEO-0702, MAT-GEO-0305, MAT-GEO-0501. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Geometry result classified empty/point/multiple/line/contained/coincident/degenerate explicitly. Coordinates algebraic exact with branch IDs, no numerical proximity for incidence. Construction DAG includes source IDs and explicit branch choice, no consumer GUI.

## Individual operation contracts
### geometry.intersect
- Kernel prerequisites: MAT-GEO-0302, MAT-GEO-0401.
- Admitted domain: R.
- Arguments: objects:[{kind:line|plane|circle,parameters:Vec}],dimension:N.
- Payload: classification,points or affine_set,certificate.
- Exact or independently derived acceptance key: unit circles centers(0,0),(1,0): (1/2,±sqrt3/2).
- Negative/adversarial cases: coincident not two points.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### geometry.conic_classify
- Kernel prerequisites: MAT-GEO-0303.
- Admitted domain: Q.
- Arguments: coefficients:Vec ordered A,B,C,D,E,F.
- Payload: kind,rank,center?,invariants.
- Exact or independently derived acceptance key: x²−y²=0 crossing lines.
- Negative/adversarial cases: discriminant only ignores degeneracy.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### geometry.measure
- Kernel prerequisites: MAT-GEO-0304.
- Admitted domain: Q.
- Arguments: kind:polygon_area|tetra_volume,vertices:[Vec].
- Payload: signed/absolute measure:Q,orientation.
- Exact or independently derived acceptance key: unit tetra1/6.
- Negative/adversarial cases: self-intersecting polygon.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### geometry.hull_clip
- Kernel prerequisites: MAT-GEO-0701, MAT-GEO-0702.
- Admitted domain: Q.
- Arguments: kind:hull|clip|point_in_polygon,points:[Vec],second:[Vec] optional,query:Vec optional.
- Payload: polygon/segment/point/empty or classification.
- Exact or independently derived acceptance key: unit squares overlap half area.
- Negative/adversarial cases: lost touching segment.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### geometry.construct
- Kernel prerequisites: MAT-GEO-0305, MAT-GEO-0501.
- Admitted domain: R.
- Arguments: nodes:[{id,operation,dependencies,parameters,branch?}].
- Payload: typed node values,statuses,proof predicates.
- Exact or independently derived acceptance key: midpoint(0,0),(2,2)=(1,1).
- Negative/adversarial cases: cyclic, wrong branch.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0614.rs (proposed path)
- crates/python/tests/mat_api_0614.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2068, MAT-API-2069, MAT-API-2070, MAT-API-2071, MAT-API-2072. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
