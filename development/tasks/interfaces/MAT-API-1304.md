# MAT-API-1304 — Statistical, discrete, geometric and educational capability depth — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-STA-1301, MAT-STA-1302, MAT-STA-1303, MAT-DIS-1301, MAT-DIS-1302, MAT-GEO-1301, MAT-VIS-1301, MAT-EDU-1301, MAT-EDU-1302. Proposed operations only.

## Operation-level instructions
### statistics.welch_fractional_df
Kernel MAT-STA-1301; domain R; request left:Vec,right:Vec,null:Q,alternative:S,alpha:Q,width:Q; response statistic,df:Q,p_enclosure,confidence_interval,model_status.
Fixture/refusal: s1²1,s2²4,n1=n2=3 ->ν50/17, never round3. Equal variances equal n gives integer df2n−2; mean difference0 t0,p1. Reject both variances0 or claiming exact model coverage.

### statistics.rank_test_exact
Kernel MAT-STA-1302; domain Q; request kind:mann_whitney|wilcoxon_signed_rank,left:Vec,right:Vec,alternative:S,model:S; response statistic,p_value,enumeration_and_tie_certificate.
Fixture/refusal: two samples[1,2],[3,4] U1=0,two-sided p1/3; paired diffs(1,2,3) W+=6, two-sided p2/8=1/4; ties average rank. Reject ignoring ties/zeros or unpaired signed rank.

### statistics.categorical_association
Kernel MAT-STA-1303; domain Q|R; request table:[[Z]],kind:kappa|weighted_kappa|cramers_v|binary_metrics,weights:Mat optional; response statistics,denominator_and_convention_evidence.
Fixture/refusal: [[8,2],[1,9]] p_o17/20,p_e1/2,κ7/10; perfect one category p_e1 undefined. 2×2 [[2,0],[0,2]] V1. Reject row/column class swap and zero denominator default0.

### graph.tsp_exact
Kernel MAT-DIS-1301; domain Q; request graph:WeightedGraph,start:N; response tour,cost_or_no_tour,dp_certificate.
Fixture/refusal: triangle weights all1 optimum3; directed graph no return edge no tour; four-city square unit edges diagonals2 optimum4. Reject repeated vertex or omitted DP predecessor.

### optimization.knapsack_exact
Kernel MAT-DIS-1302; domain Q; request weights:[N],values:Vec,capacity:N,query:knapsack|subset_sum; response subset,optimal_value_or_existence,dp_certificate.
Fixture/refusal: weights(2,3,4),values(3,4,5),W5 optimum7 items1,2; zero weight positive included once; subset sum target1 for weights2,3 none. Reject descending/ascending in-place update reuse or fractional knapsack mistaken.

### geometry.affine_transform
Kernel MAT-GEO-1301; domain Q; request matrix:Mat,translation:Vec,objects:[GeometryObject],operation:apply|inverse|classify; response transformed_objects,classification,metric_certificate.
Fixture/refusal: A=[[0,−1],[1,0]] rotation90 det1; diag(−1,1) reflection; diag(2,2) scale2 area4; diag(2,1) not similarity. Plane normal transform inverse transpose. Reject orientation inferred from trace or applying inverse to singular map.

### visualization.contour_certified
Kernel MAT-VIS-1301; domain R; request polynomial:MVPoly,levels:Vec,viewport:Box,tolerance:Q; response level_arcs,empty_unknown_cells,gradient_data,certificates.
Fixture/refusal: f=x²+y² levels1,4 disjoint circles, singular level0 origin unresolved/point via exact proof. f=x levels0,1 vertical lines. Reject merging distinct levels or normalizing zero gradient.

### education.statistics_steps
Kernel MAT-EDU-1301; domain structured; request template:S,arguments:TypedObject,max_steps:N; response verified_result,checked_steps,model_and_trace_status.
Fixture/refusal: Bernoulli p1/3 E1/3,var2/9; sample[1,2,3] mean2,s²1 vs population2/3; contingency [[2,0],[0,2]] Pearson4, exact fixed-margin p1/3 different method. Reject treating p=.03 as probability null true.

### education.advanced_methods
Kernel MAT-EDU-1302; domain R; request problem:TypedProblem,kind:ode|multivariate_extrema,max_steps:N; response verified_result,checked_derivation,trace_status.
Fixture/refusal: y'=y² includes equilibrium0 and y=1/(C−x); y''+y=0 basis sin/cos with checked residual; f=x²+y² critical0 positive definite min; x²−y² saddle. Reject lost equilibrium or repeated root mode.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1304.rs
- crates/python/tests/mat_api_1304.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2280, MAT-API-2281, MAT-API-2282, MAT-API-2283, MAT-API-2284, MAT-API-2285, MAT-API-2286, MAT-API-2287, MAT-API-2288. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
