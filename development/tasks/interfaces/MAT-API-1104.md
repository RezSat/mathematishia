# MAT-API-1104 — Advanced structures, scientific computing and inference — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-NTH-1101, MAT-ADV-1101, MAT-ADV-1102, MAT-OPT-1101, MAT-ODE-1104, MAT-STA-1101, MAT-STA-1102, MAT-VIS-1101. Proposed operations only.

## Operation-level instructions
### number_theory.elliptic_group
Kernel MAT-NTH-1101; domain structured; request field:Q_or_prime,curve:[scalar,scalar],point:ECPoint,operation:add|multiply|count,second optional,scalar:Z optional; response point_or_count,curve_and_group_certificate.
Fixture/refusal: E:y²=x³−x over Q, (0,0) order2; E:y²=x³+1 over Q,(0,1) double=(0,−1), triple infinity. Over F5 latter nonsingular count6. Reject singular curve or off-curve point, division by zero on inverse.

### group.permutation_enumerate
Kernel MAT-ADV-1101; domain finite; request degree:N,generators:[[N]],point:N optional; response elements,word_witnesses,closure,order_or_lower_bound.
Fixture/refusal: Generators (01),(12) on3 produce S3 order6, orbit3, stabilizer2. Cycle (012) generates order3. Empty generators identity. Reject nonbijective array and incomplete closure order claim.

### geometry.differential_forms
Kernel MAT-ADV-1102; domain Q; request form:PolynomialForm,operation:wedge|exterior_derivative|pullback|stokes,second optional,map optional,box optional; response form_or_integral,orientation_certificate.
Fixture/refusal: d(x dy)=dx∧dy; dy∧dx=−dx∧dy; pullback dx∧dy by (u+v,u−v) =−2 du∧dv; on unit square ∫d(x dy)=1 boundary1. Reject wrong orientation or repeated index.

### optimization.mixed_integer_linear
Kernel MAT-OPT-1101; domain Q; request constraints:[AffineRelation],objective:Vec,box:Box,integer_indices:[N]; response incumbent,global_bound,branch_certificates,status.
Fixture/refusal: max x+y s.t.2x+2y≤5,0≤x,y≤3 integers optimum2, LP bound2.5; mixed x integer,y continuous max x+y s.t.x≤1.5,y≤.5 ->1.5. Reject pruning by rounded objective or branch omission.

### ode.linear_index_one_dae
Kernel MAT-ODE-1104; domain R; request A:Mat,B:Mat,C:Mat,D:Mat,f:[Poly],g:[Poly],initial:Vec,algebraic_initial:Vec optional; response reduced_system,solution_or_enclosure,consistency_certificate.
Fixture/refusal: x'=z,0=x+z ->x=e^-t x0,z=−x; supplied x0=1,z0=0 inconsistent. x'=z,0=z−t ->x=x0+t²/2,z=t. Reject singular D and ignored initial algebraic consistency.

### statistics.contingency_test
Kernel MAT-STA-1101; domain Q|R; request table:[[Z]],method:pearson|fixed_margin_exact,model:S,width:Q; response statistic,df,p_value,method_and_assumptions.
Fixture/refusal: [[2,0],[0,2]] Pearson4,df1, exact p1/3; [[1,1],[1,1]] Pearson0,p1; zero margin handled explicitly. Reject unverified enumeration, asymptotic p labeled exact.

### statistics.ols_inference
Kernel MAT-STA-1102; domain R; request design:Mat,response:Vec,contrast:Vec,null:Q,model:S,width:Q; response coefficients,covariance,statistic,df,p_or_unsupported.
Fixture/refusal: X intercept+ x=(0,1,2),y=(1,2,2): β=(7/6,1/2),SSE1/6,df1; slope variance1/12,t for slope0=√3. Perfect fit SSE0 degenerate. Reject rank deficient or no model assumption.

### visualization.implicit_surface_patches
Kernel MAT-VIS-1101; domain R; request polynomial:MVPoly,box:Box,tolerance:Q; response regular_patches,empty_cells,unknown_cells,certificates.
Fixture/refusal: F=z−x−y on base[0,1]²,z[-1,3] regular, slopes1,1; sphere full box unresolved but exterior boxes excluded; F=xyz near origin singular. Reject sampling signs as proof.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1104.rs
- crates/python/tests/mat_api_1104.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2219, MAT-API-2220, MAT-API-2221, MAT-API-2222, MAT-API-2223, MAT-API-2224, MAT-API-2225, MAT-API-2226. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
