# MAT-API-0621 — Structured mathematical visualization route specifications

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-VIS-0101, MAT-VIS-0304, MAT-VIS-0301, MAT-VIS-0302, MAT-VIS-0701, MAT-VIS-0303, MAT-STA-0307, MAT-VIS-0501. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Visualization output typed data, not consumer frontend. Preserve mathematical exact landmarks, cell uncertainty, parameter interval, disconnected segments and axes. Numeric display positions never proof of topology.

## Individual operation contracts
### visual.plot_explicit
- Kernel prerequisites: MAT-VIS-0101, MAT-VIS-0304.
- Admitted domain: R.
- Arguments: source:E,variable:S,window:Interval,tolerance:Q.
- Payload: segments,cells,exact_landmarks,holes,uncertainty.
- Exact or independently derived acceptance key: (x²−1)/(x−1) hole(1,2).
- Negative/adversarial cases: join across pole.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### visual.plot_parametric_polar
- Kernel prerequisites: MAT-VIS-0301.
- Admitted domain: R.
- Arguments: kind:parametric|polar,sources:[E],parameter:S,interval:Interval,tolerance:Q.
- Payload: parameter_cells,coordinate_boxes,samples,status.
- Exact or independently derived acceptance key: r1 at0 (1,0).
- Negative/adversarial cases: negative radius mishandled.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### visual.implicit_region
- Kernel prerequisites: MAT-VIS-0302, MAT-VIS-0701.
- Admitted domain: R.
- Arguments: polynomial:MVPoly,box:Box,relation:S,tolerance:Q.
- Payload: classified_cells,edge_roots,regular_arcs,unknown.
- Exact or independently derived acceptance key: circle outside [2,3]² no roots.
- Negative/adversarial cases: saddle falsely connected.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### visual.surface_vector_field
- Kernel prerequisites: MAT-VIS-0303.
- Admitted domain: R.
- Arguments: kind:surface|vector_field,sources:[E],variables:[S],box:Box,tolerance:Q.
- Payload: cells,samples,vectors,domain_uncertainty.
- Exact or independently derived acceptance key: z=x²+y² at(1,2)=5.
- Negative/adversarial cases: mesh across undefined.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### visual.statistical_plot
- Kernel prerequisites: MAT-STA-0307.
- Admitted domain: Q.
- Arguments: data:Vec,kind:histogram|boxplot,edges:Vec optional,quartile_method:S.
- Payload: bins/counts/density or quartiles/whiskers/outliers.
- Exact or independently derived acceptance key: [0,1,2] edges[0,1,2] counts1,2.
- Negative/adversarial cases: wrong last-bin closure.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### visual.number_line
- Kernel prerequisites: MAT-VIS-0501.
- Admitted domain: R.
- Arguments: set:Set,window:Interval,tolerance:Q.
- Payload: segments,endpoint_markers,arrows,uncertainty.
- Exact or independently derived acceptance key: x²>=1 two rays closed ±1.
- Negative/adversarial cases: pixel merge semantic endpoints.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0621.rs (proposed path)
- crates/python/tests/mat_api_0621.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2107, MAT-API-2108, MAT-API-2109, MAT-API-2110, MAT-API-2111, MAT-API-2112. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
