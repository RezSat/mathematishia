# MAT-API-1001 — Numerical matrix decomposition and minimal polynomial public parity

v1 | specification_drafted | issue #185 | high risk | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-LIN-1001, MAT-LIN-1002, MAT-LIN-1003, MAT-LIN-1004. Proposed routes only.

## Operation contracts
### matrix.householder_qr
- Kernel MAT-LIN-1001; domain Q.
- Request: matrix:Mat,width:Q.
- Result: Q,R,residual_bound,orthogonality_bound,rank_status.
- Fixture keys and refusals: [3;4] yields norm5 and exact QR; I exact. [[1,1],[0,0]] rank1. Reject deleted subdiagonal without residual, m<n outside slice, zero reflector division.

### matrix.least_squares_certified
- Kernel MAT-LIN-1002; domain Q.
- Request: matrix:Mat,rhs:Vec,width:Q.
- Result: candidate,gradient_residual,error_bound,rank_status.
- Fixture keys and refusals: A=[[1,0],[1,1],[1,2]],b=(1,2,2) ->(7/6,1/2), residual²1/6. A=[1;1],b=(0,2) ->x1, g0 although residual nonzero. Reject unproved s>0.

### matrix.svd_certified
- Kernel MAT-LIN-1003; domain Q.
- Request: matrix:Mat,width:Q.
- Result: singular_intervals,U,V,reconstruction_and_orthogonality_bounds,rank_status.
- Fixture keys and refusals: diag(3,4) singular4,3; all-ones 2×2 singular2,0; repeated values nonunique. Reject forged V or individual residual asserted full spectrum.

### matrix.minimal_polynomial
- Kernel MAT-LIN-1004; domain Q.
- Request: matrix:Mat,exponent:Z optional.
- Result: monic_polynomial,annihilation_and_minimality_certificate,power optional.
- Fixture keys and refusals: diag(2,2,3) m=(t−2)(t−3); Jordan [[2,1],[0,2]] m=(t−2)²; zero m=t; I m=t−1. Reject annihilation alone as minimality.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). Review exact structured type grammar, domain, shape, witness provenance, guards, completeness, requested/achieved width. Reject extra/duplicate fields, malformed scalars, wrong domain, forged certificates and excess resource before allocation. Add shared Rust decoder/dispatcher, CLI stdin JSON and Python operation_json transport only; preserve legacy stable IDs. Charge single cumulative context. Compare full mathematical payload/status/guard/certificate across native Rust, CLI and installed Python tests for every positive and negative fixture, not formatting. Independent enclosure inclusion/error review, legacy regression, release artifact parity MAT-API-0622 and actual cargo fmt/check/clippy/test --workspace. No advertisement before verified kernel dependencies and independent mathematical review.

## Proposed ownership
- crates/frontend/src/operation.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/cli/src/operation.rs (proposed)
- crates/python/src/operation.rs (proposed)
- crates/cli/tests/mat_api_1001.rs (proposed)
- crates/python/tests/mat_api_1001.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2179, MAT-API-2180, MAT-API-2181, MAT-API-2182. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
