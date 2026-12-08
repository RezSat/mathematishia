# MAT-API-1202 — Sparse numerical linear algebra and optimization — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-LIN-1201, MAT-LIN-1202, MAT-LIN-1203, MAT-NUM-1201, MAT-OPT-1201, MAT-OPT-1202. Proposed operations only.

## Operation-level instructions
### matrix.sparse_pcg
Kernel MAT-LIN-1201; domain Q; request matrix:SparseMat,rhs:Vec,initial:Vec,width:Q; response candidate,residual,error_bound_or_unknown,accuracy.
Fixture/refusal: diag(2,100) preconditioner exact, b=(2,100) from0 yields(1,1) one step; A=[[4,1],[1,3]] solution(1/11,7/11) for b=(1,2). Reject nonpositive diag or residual computed only recursively.

### matrix.gmres_reference
Kernel MAT-LIN-1202; domain Q; request matrix:SparseMat,rhs:Vec,initial:Vec,subspace:N,width:Q; response candidate,minimal_residual_certificate,forward_error optional.
Fixture/refusal: A=[[1,1],[0,2]],b=(1,2),x0=0 ->(0,1) in≤2 independent steps. Singular A diag(1,0),b=(1,1) residual cannot vanish; not proof no solution without rank witness. Reject fake orthogonality or small residual as exact.

### matrix.sparse_ritz
Kernel MAT-LIN-1203; domain R; request matrix:SparseMat,start:Vec,subspace:N,width:Q; response ritz_values,vector_residuals,outer_spectral_bounds,coverage_status.
Fixture/refusal: A diagonal(1,3), start(1,1), k2 spans full, Ritz1,3. Start(1,0) only eigen1, no claim eigen3 absent. Reject vector residual0 used to count all eigenvalues.

### numeric.interval_linear_solve
Kernel MAT-NUM-1201; domain R; request matrix:[[Interval]],rhs:Box,inverse_candidate:Mat optional; response solution_box,nonsingularity_certificate_or_unknown.
Fixture/refusal: A=[2,3],b=[4,4], R=2/5, x0=8/5, q1/5, solution set [4/3,2] contained. Exact A=2,b4 gives singleton2. A interval contains0 fails uniqueness. Reject using center determinant only.

### optimization.convex_box_min
Kernel MAT-OPT-1201; domain Q|R; request objective:MVPoly,box:Box,initial:Vec,tolerance:Q,strong_convexity_certificate; response candidate,lower_upper_gap,distance_bound.
Fixture/refusal: f=(x−2)² on[0,1], optimum1, gradient−2 but projected point1, gap0; f=x² on[-1,1] optimum0. Reject applying unconstrained gradient norm as necessary boundary stop.

### optimization.nonlinear_least_squares
Kernel MAT-OPT-1202; domain R; request residuals:[MVPoly],initial:Vec,box:Box,tolerance:Q; response candidate,objective,local_optimality_certificate_or_unknown.
Fixture/refusal: r=(x−1,2x−2) minimum1 exact; r=x²−1 has minima±1, starting near+1 cert only local, x0 stationary maximum not min. Reject interpreting zero gradient as global or omitted residual Hessian term.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1202.rs
- crates/python/tests/mat_api_1202.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2233, MAT-API-2234, MAT-API-2235, MAT-API-2236, MAT-API-2237, MAT-API-2238. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
