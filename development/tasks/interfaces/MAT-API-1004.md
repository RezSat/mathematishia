# MAT-API-1004 — Finite-element, inference and secure notation public parity

v1 | specification_drafted | issue #185 | high risk | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ODE-1001, MAT-STA-1001, MAT-IO-1001. Proposed routes only.

## Operation contracts
### pde.poisson_fem_1d
- Kernel MAT-ODE-1001; domain Q.
- Request: nodes:Vec,diffusivities:Vec,forcing:[Poly].
- Result: nodal_solution,discrete_residual,energy,continuum_error optional.
- Fixture keys and refusals: −u''=2 on[0,1], nodes0,1/2,1 ->middle1/4, stiffness4,load1; continuum x(1−x), energy error²1/12. Reject nonpositive k and zero residual called exact continuum.

### statistics.binomial_confidence
- Kernel MAT-STA-1001; domain R.
- Request: successes:N,trials:N,alpha:Q,width:Q,model:S.
- Result: endpoint_enclosures,conservative_interval,coverage_certificate.
- Fixture keys and refusals: n1,k0,α1/20 ->[0,39/40]; k1 ->[1/40,1]; n2,k1 L=1−sqrt(39/40),U=sqrt(39/40). Reject swapped tails and invalid k.

### notation.mathml_content
- Kernel MAT-IO-1001; domain structured.
- Request: mode:parse|render,input:S,domain:S.
- Result: expression_or_xml,guards,diagnostics.
- Fixture keys and refusals: apply divide ci x ci x preserves x≠0; integer2 + rational1/3 ->7/3. Reject csymbol, DTD/entity, mfrac heuristic, oversized tree.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). Review exact structured type grammar, domain, shape, witness provenance, guards, completeness, requested/achieved width. Reject extra/duplicate fields, malformed scalars, wrong domain, forged certificates and excess resource before allocation. Add shared Rust decoder/dispatcher, CLI stdin JSON and Python operation_json transport only; preserve legacy stable IDs. Charge single cumulative context. Compare full mathematical payload/status/guard/certificate across native Rust, CLI and installed Python tests for every positive and negative fixture, not formatting. Independent enclosure inclusion/error review, legacy regression, release artifact parity MAT-API-0622 and actual cargo fmt/check/clippy/test --workspace. No advertisement before verified kernel dependencies and independent mathematical review.

## Proposed ownership
- crates/frontend/src/operation.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/cli/src/operation.rs (proposed)
- crates/python/src/operation.rs (proposed)
- crates/cli/tests/mat_api_1004.rs (proposed)
- crates/python/tests/mat_api_1004.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2194, MAT-API-2195, MAT-API-2196. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
