# MAT-API-0618 — Optimization and operations-research routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-OPT-0701, MAT-OPT-0401, MAT-OPT-0501, MAT-OPT-0702, MAT-OPT-0703, MAT-OPT-0704. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Explicit max/min, feasible set, exact certificates and bound gap. Nonoptimal feasible incumbent not optimum; LP infeasible and unbounded witnesses distinct.

## Individual operation contracts
### optimization.linear_program
- Kernel prerequisites: MAT-OPT-0701, MAT-OPT-0401.
- Admitted domain: Q.
- Arguments: A:Mat,b:Vec,c:Vec,sense:max|min,form:standard|inequality.
- Payload: optimal primal/dual|infeasible Farkas|unbounded ray|partial.
- Exact or independently derived acceptance key: max3x+2y x+y<=4,x<=2,x,y>=0 ->(2,2),10.
- Negative/adversarial cases: missing dual, infeasible basis.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### optimization.integer_program
- Kernel prerequisites: MAT-OPT-0501.
- Admitted domain: Z|Q.
- Arguments: A:Mat,b:Vec,c:Vec,box:Box,integer_indices:[N].
- Payload: incumbent,lower/upper_bound,optimality_status.
- Exact or independently derived acceptance key: max x+y<=5/2 integers ->2.
- Negative/adversarial cases: unexplored branch marked optimum.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### optimization.min_cost_flow
- Kernel prerequisites: MAT-OPT-0702.
- Admitted domain: structured.
- Arguments: vertices:[S],edges with capacities/costs,supply:[Z].
- Payload: flow,cost,potentials or infeasible cut.
- Exact or independently derived acceptance key: 2×2 assignment [[1,3],[2,1]] cost2.
- Negative/adversarial cases: negative residual cycle.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### optimization.convex_quadratic
- Kernel prerequisites: MAT-OPT-0703.
- Admitted domain: Q.
- Arguments: H:Mat,c:Vec,A:Mat,b:Vec,E:Mat optional,d:Vec optional.
- Payload: optimizer:Vec,value:Q,multipliers,KKT proof.
- Exact or independently derived acceptance key: min (x−2)²+(y−2)², x+y<=2 ->(1,1).
- Negative/adversarial cases: negative multiplier.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### optimization.box_global
- Kernel prerequisites: MAT-OPT-0704.
- Admitted domain: R.
- Arguments: objective:MVPoly,box:Box,tolerance:Q.
- Payload: value_enclosure:Interval,feasible_point:Vec,unresolved_boxes.
- Exact or independently derived acceptance key: x²−x on[0,1] min−1/4 enclosed.
- Negative/adversarial cases: sample lower bound.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0618.rs (proposed path)
- crates/python/tests/mat_api_0618.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2091, MAT-API-2092, MAT-API-2093, MAT-API-2094, MAT-API-2095. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
