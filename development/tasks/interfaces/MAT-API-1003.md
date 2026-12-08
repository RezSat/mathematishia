# MAT-API-1003 — Special-function continuation and exact multivariate calculus public parity

v1 | specification_drafted | issue #185 | high risk | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-TRN-1001, MAT-TRN-1002, MAT-TRN-1003, MAT-MUL-1001, MAT-MUL-1002. Proposed routes only.

## Operation contracts
### special.gamma_real_continuation
- Kernel MAT-TRN-1001; domain R.
- Request: argument:Q,reciprocal:B,width:Q.
- Result: enclosure_or_pole,recurrence_certificate.
- Fixture keys and refusals: Γ(−1/2)=−2√π; Γ(−3/2)=4√π/3; Γ0 pole, reciprocalΓ(−2)=0. Reject near-integer rounding or wrong sign.

### special.exponential_integral_real
- Kernel MAT-TRN-1002; domain R.
- Request: argument:Q,width:Q.
- Result: enclosure,series_and_constant_error_bounds,branch_status.
- Fixture keys and refusals: Ei(−1)∈(−1,0) by −∫1∞e^-t/t; Ei1>γ. γ∈[H_n−ln n−1/n,H_n−ln n]. Reject missing constant uncertainty, x0.

### special.zeta_positive_real
- Kernel MAT-TRN-1003; domain R.
- Request: argument:Q,width:Q.
- Result: enclosure_or_pole,continuation_and_tail_certificate.
- Fixture keys and refusals: ζ(1/2)<0 by η positive and negative denominator; ζ2>1; η1=ln2 but ζ1 pole. Crosscheck integer series. Reject omitted tail and pole division.

### multivariate.integrate_polygon
- Kernel MAT-MUL-1001; domain Q.
- Request: polynomial:MVPoly,vertices:[Vec].
- Result: value,triangulation_and_moment_certificate.
- Fixture keys and refusals: Right unit triangle ∫1=1/2,∫x=1/6,∫xy=1/24; unit square ∫(x²+y²)=2/3. Reject overlapping triangles and signed determinant used unsigned.

### vector_field.polynomial_potential
- Kernel MAT-MUL-1002; domain Q.
- Request: field:[MVPoly],start:Vec optional,end:Vec optional,path:[Poly] optional.
- Result: potential_or_counterexample,line_integral optional,gradient_certificate.
- Fixture keys and refusals: F=(2xy,x²) φ=x²y, from(0,0) to(1,2) integral2; F=(-y,x) not conservative. Reject punctured-plane curl-free generalization.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). Review exact structured type grammar, domain, shape, witness provenance, guards, completeness, requested/achieved width. Reject extra/duplicate fields, malformed scalars, wrong domain, forged certificates and excess resource before allocation. Add shared Rust decoder/dispatcher, CLI stdin JSON and Python operation_json transport only; preserve legacy stable IDs. Charge single cumulative context. Compare full mathematical payload/status/guard/certificate across native Rust, CLI and installed Python tests for every positive and negative fixture, not formatting. Independent enclosure inclusion/error review, legacy regression, release artifact parity MAT-API-0622 and actual cargo fmt/check/clippy/test --workspace. No advertisement before verified kernel dependencies and independent mathematical review.

## Proposed ownership
- crates/frontend/src/operation.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/cli/src/operation.rs (proposed)
- crates/python/src/operation.rs (proposed)
- crates/cli/tests/mat_api_1003.rs (proposed)
- crates/python/tests/mat_api_1003.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2189, MAT-API-2190, MAT-API-2191, MAT-API-2192, MAT-API-2193. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
