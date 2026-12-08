# MAT-API-0612 — Validated numerical IVP and finite-mode PDE routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ODE-0701, MAT-ODE-0702, MAT-ODE-0703, MAT-ODE-0501, MAT-ODE-0704. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Time tube and endpoint enclosure distinct, local existence/uniqueness, approximate discrete continuum error explicit. PDE finite modes exact symbolic, no unsupported arbitrary initial expansion.

## Individual operation contracts
### ode.validated_ivp
- Kernel prerequisites: MAT-ODE-0701, MAT-ODE-0702.
- Admitted domain: R.
- Arguments: field:[MVPoly],variables:[S],time:Interval,initial:Box,step:Q,width:Q,order:N.
- Payload: steps:[{time:Interval,tube:Box,endpoint:Box}],certified_time,accuracy.
- Exact or independently derived acceptance key: y'=y from1 step.1 contains exp(.1).
- Negative/adversarial cases: Picard condition fails, no false accuracy.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### ode.stiff_linear_reference
- Kernel prerequisites: MAT-ODE-0703.
- Admitted domain: R.
- Arguments: lambda:Q,initial:Q,step:Q,count:N.
- Payload: discrete_values:Vec,continuum_error:Interval,stability.
- Exact or independently derived acceptance key: λ100,h.1 two steps1/121.
- Negative/adversarial cases: stability not accuracy.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### pde.finite_modes
- Kernel prerequisites: MAT-ODE-0501, MAT-ODE-0704.
- Admitted domain: R.
- Arguments: kind:heat|wave|poisson,lengths:Vec,parameters:Vec,modes:[indices and exact coefficients].
- Payload: expression:ExprResult,boundary_initial_proof,regularity.
- Exact or independently derived acceptance key: heat L1,κ1,mode1 ->e^-π²t sinπx.
- Negative/adversarial cases: zero mode Dirichlet, wrong sign.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0612.rs (proposed path)
- crates/python/tests/mat_api_0612.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2059, MAT-API-2060, MAT-API-2061. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
