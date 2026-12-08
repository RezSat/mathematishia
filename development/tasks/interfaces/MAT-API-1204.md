# MAT-API-1204 — Number theory, tensor algebra, discrete mathematics and statistical inference — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-NTH-1201, MAT-NTH-1202, MAT-ADV-1201, MAT-DIS-1201, MAT-DIS-1202, MAT-STA-1201, MAT-STA-1202, MAT-STA-1203, MAT-STA-1204. Proposed operations only.

## Operation-level instructions
### number_theory.prime_certificate
Kernel MAT-NTH-1201; domain Z; request n:Z,certificate optional; response prime_or_composite_or_unresolved,verified_witness.
Fixture/refusal: n13,n−1=12,F=4>sqrt13,q2,a2:2^12=1,2^6=12≠1 gcd11,13=1; n15 no certificate, divisor3. Reject F≤sqrt n, unproved q, cyclic cert.

### number_theory.quadratic_ideal
Kernel MAT-NTH-1202; domain structured; request radicand:Z,basis:[[Z]],operation:validate|norm|membership,element:[Z,Z] optional; response ideal_status,index,membership_certificate.
Fixture/refusal: d5 ω²=ω+1, normω=−1 unit; d−1 Gaussian, principal(1+i) index2. Lattice span(2,0),(0,1) in Z[i] not ideal since i*i=−1 not member. Reject nonsquarefree d.

### tensor.indexed_contract
Kernel MAT-ADV-1201; domain Q; request tensors:[IndexedTensor],free_indices:[S],metric:Mat optional; response tensor,contraction_and_symmetry_certificate.
Fixture/refusal: δ^i_j v^j=v^i; antisymmetric A_ii=0, A_12=−A_21; metric diag(2,3), lower vector(1,1)->(2,3). Reject repeated index three times or wrong variance.

### graph.spanning_tree_count
Kernel MAT-DIS-1201; domain Z|Q; request vertex_count:N,edges:[{from:N,to:N,weight:Q}]; response count_or_weighted_sum,laplacian_determinant_certificate.
Fixture/refusal: K3 count3; path4 count1; K4 count16; disconnected0. Two vertices with3 parallel edges count3. Reject loop counted degree/tree or weighted result called count.

### logic.sat_certified
Kernel MAT-DIS-1202; domain finite; request formula:BooleanAst,query:sat|tautology; response truth_status,assignment_or_unsat_certificate.
Fixture/refusal: (p∨q)∧¬p∧¬q unsat; p∨¬p sat all assignments but SAT not tautology proof (tautology check unsat negation). Reject missing branch or forged unit reason.

### distribution.multivariate_normal
Kernel MAT-STA-1201; domain R; request mean:Vec,covariance:Mat,query:affine|conditional|density,parameters:TypedObject,width:Q; response moments_or_density_enclosure,model_and_rank_certificate.
Fixture/refusal: μ0,Σ=[[1,1/2],[1/2,1]], X1|X2=2 ->mean1,var3/4. Independent diagonal unchanged. Σ all ones rank1 no full density. Reject nonPSD or conditioning inverse singular.

### statistics.poisson_regression
Kernel MAT-STA-1202; domain R; request design:Mat,counts:[Z],penalty:Q,width:Q; response candidate,gradient_and_global_error_certificate.
Fixture/refusal: Intercept-only y=(1,1),λ1 optimumβ0 exactly (gradient0). y=(0,0) optimum negative finite with penalty; unpenalized may no finite MLE. Reject negative counts or λ0, gradient enclosure not achieved.

### statistics.ks_two_sample
Kernel MAT-STA-1203; domain Q; request left:Vec,right:Vec,method:permutation|no_ties_dp,model:S; response statistic,p_value_or_unresolved,enumeration_certificate.
Fixture/refusal: samples[0,1],[2,3] D1, two-sided exact p2/6=1/3; identical samples D0,p1; tied samples evaluate pooled jumps. Reject no-ties DP used with ties or <= threshold wrong tail.

### statistics.adjust_pvalues
Kernel MAT-STA-1204; domain Q|R; request p_values:[Q_or_Interval],method:bonferroni|holm|bh,alpha:Q,model:S; response adjusted_values,decisions,assumptions.
Fixture/refusal: p=(.01,.04,.03), Holm adjusted(.03,.06,.06), BH(.03,.04,.04); Bonferroni(.03,.12,.09). Ties stable same adjustment. Reject invalid p or exact decision on straddling interval.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1204.rs
- crates/python/tests/mat_api_1204.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2246, MAT-API-2247, MAT-API-2248, MAT-API-2249, MAT-API-2250, MAT-API-2251, MAT-API-2252, MAT-API-2253, MAT-API-2254. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
