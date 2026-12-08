# MAT-API-1303 — Matrix functions, constrained optimization and financial mathematics — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-LIN-1301, MAT-LIN-1302, MAT-LIN-1303, MAT-OPT-1301, MAT-APP-1301, MAT-APP-1302. Proposed operations only.

## Operation-level instructions
### matrix.sparse_ldl
Kernel MAT-LIN-1301; domain Q; request matrix:SparseMat,ordering:S,rhs:Vec optional; response permutation,L,D,spd_status,solution_and_certificate optional.
Fixture/refusal: A=[[4,2],[2,3]] L21=1/2,D=(4,2); tridiagonal SPD fill limited natural; A=[[1,2],[2,1]] pivot second−3 not SPD. Reject ignoring fill edge or nonpositive D claimed SPD.

### matrix.generalized_symmetric_spectrum
Kernel MAT-LIN-1302; domain R; request A:Mat,B:Mat,width:Q; response eigenvalue_intervals,multiplicity_counts,spd_and_inertia_certificate.
Fixture/refusal: A=diag(2,6),B=diag(1,2) eigen2,3; B=I previous symmetric. B singular invalid for this scope. Reject treating generalized eigenvalue as ordinary eigenvalue of A.

### matrix.spd_function
Kernel MAT-LIN-1303; domain R; request matrix:Mat,function:sqrt|log,width:Q; response matrix_enclosure,spectral_and_series_certificate.
Fixture/refusal: A=diag(1,4) sqrt diag(1,2), log diag(0,ln4); A=I exact; negative eigenvalue outside scope. Reject elementwise log/sqrt or unverified λ_min>0.

### optimization.polynomial_curve_extrema
Kernel MAT-OPT-1301; domain R; request objective:MVPoly,constraint:MVPoly,box:Box optional,compactness_certificate optional; response extrema_values,locations_or_sets,coverage_certificate.
Fixture/refusal: f=x+y on unit circle min−sqrt2,max sqrt2, matching coordinates; g=x²+y²=0 singular singleton; f=x²+y² on circle constant1 all points, prove ideal membership. Reject omitted boundary or unproved compactness.

### finance.european_option_model
Kernel MAT-APP-1301; domain R; request spot:Q,strike:Q,time:Q,volatility:Q,rate:Q,dividend_rate:Q,width:Q; response call_put_enclosures,model_and_parity_certificate.
Fixture/refusal: S=K=100,T0 call/put0; S110,K100,T0 call10; r=q=0,S=K implies C=P; σ0 deterministic. Reject negative volatility or claiming market price guarantee.

### actuarial.multistate_reserve
Kernel MAT-APP-1302; domain Q; request transitions:[Mat],discounts:Vec,start_cashflows:[Vec],transition_cashflows:[Mat],terminal:Vec,initial:Vec; response reserves,expected_present_value,recursion_certificate.
Fixture/refusal: two states alive/dead with death prob1/5 then1/4, no interest, death benefit100 and premiums due alive -> prior P=200/9. All absorbing dead no future premiums, reserve0 if no payments. Reject row sums≠1 or payment timing mismatch.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1303.rs
- crates/python/tests/mat_api_1303.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2274, MAT-API-2275, MAT-API-2276, MAT-API-2277, MAT-API-2278, MAT-API-2279. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
