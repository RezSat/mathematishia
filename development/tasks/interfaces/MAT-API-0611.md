# MAT-API-0611 — Symbolic ODE and boundary condition routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ODE-0301, MAT-ODE-0302, MAT-ODE-0310, MAT-ODE-0304, MAT-ODE-0305, MAT-ODE-0401, MAT-ODE-0306, MAT-ODE-0307. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Typed ODE statement distinguishes independent/dependent variables, order, coefficients, initial/boundary conditions, connected interval and parameter constants. Verification evidence for solution substitution, completeness of admitted basis, equilibrium and singular restrictions. No arbitrary prose differential equation parser required.

## Individual operation contracts
### ode.separable_polynomial
- Kernel prerequisites: MAT-ODE-0301.
- Admitted domain: R.
- Arguments: g:Poly,h:Poly,independent:S,dependent:S,initial:{x:Q,y:Q} optional.
- Payload: equilibria,implicit/explicit branches,guards,local_uniqueness.
- Exact or independently derived acceptance key: y'=y² initial1 at0 ->1/(1−x), x<1 component.
- Negative/adversarial cases: lost zero equilibrium.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### ode.exact_potential
- Kernel prerequisites: MAT-ODE-0302.
- Admitted domain: Q|R.
- Arguments: M:MVPoly,N:MVPoly,variables:[S,S],initial:Vec optional.
- Payload: potential:MVPoly,constant?,exactness_status.
- Exact or independently derived acceptance key: M=2xy+1,N=x²+2y ->x²y+x+y².
- Negative/adversarial cases: nonexact mislabeled unsolvable.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### ode.linear_first_order
- Kernel prerequisites: MAT-ODE-0310.
- Admitted domain: R.
- Arguments: p:E,q:E,variable:S,interval,initial optional.
- Payload: integrating_factor,primitive/implicit integral,solution,conditions.
- Exact or independently derived acceptance key: y'+2xy=0 ->C e^-x².
- Negative/adversarial cases: cross singularity.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### ode.constant_coeff
- Kernel prerequisites: MAT-ODE-0304, MAT-ODE-0305, MAT-ODE-0401.
- Admitted domain: R.
- Arguments: coefficients:Vec,forcing polynomial_exp optional,initial_derivatives:Vec optional.
- Payload: basis,particular?,constants_solution,completeness.
- Exact or independently derived acceptance key: y''+y=0 ->C cos x+D sin x.
- Negative/adversarial cases: missing repeated/conjugate mode.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### ode.linear_bvp
- Kernel prerequisites: MAT-ODE-0306.
- Admitted domain: R.
- Arguments: equation,verified_basis,conditions:[{point:Q,derivative:N,value:Q}].
- Payload: empty|unique|affine,solution,rank_proof.
- Exact or independently derived acceptance key: y''=1,y0=y1=0 ->(x²−x)/2.
- Negative/adversarial cases: inconsistent conditions.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### ode.formal_series
- Kernel prerequisites: MAT-ODE-0307.
- Admitted domain: Q.
- Arguments: a:Poly,b:Poly,c:Poly,d:Poly,initial:Vec,order:N.
- Payload: coefficients:Vec,residual_order,formal:true.
- Exact or independently derived acceptance key: y''+y=0,y0=0,y1=1 ->x−x³/6+x⁵/120.
- Negative/adversarial cases: singular center.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0611.rs (proposed path)
- crates/python/tests/mat_api_0611.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2053, MAT-API-2054, MAT-API-2055, MAT-API-2056, MAT-API-2057, MAT-API-2058. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
