# MAT-API-1203 — Scientific differential equations, control, signals and transforms — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ODE-1201, MAT-ODE-1202, MAT-APP-1201, MAT-APP-1202, MAT-TRN-1201, MAT-TRN-1202, MAT-TRN-1203. Proposed operations only.

## Operation-level instructions
### ode.delay_linear_steps
Kernel MAT-ODE-1201; domain R; request a:Q,b:Q,delay:Q,history:Poly,forcing:Poly,segments:N; response piecewise_solution,history_and_join_certificate.
Fixture/refusal: y'=y(t−1),φ=1 on[-1,0]: y=1+t on[0,1], next y=2+(t²−1)/2 on[1,2] (derivative t); at2=7/2. b0 ordinary ODE. Reject using current y in place delayed or missing history.

### pde.poisson_fem_2d
Kernel MAT-ODE-1202; domain Q; request vertices:[Vec],triangles:[[N,N,N]],diffusivity:Vec,forcing:[MVPoly]; response nodal_solution,assembly_residual,energy,continuum_error optional.
Fixture/refusal: Unit right triangle all boundary ->zero discrete field despite nonzero forcing; square with center interior and four triangles, k1,f1: center stiffness4, load1/3, center1/12. Reject inverted/overlapping mesh or zero algebraic residual called exact continuum.

### control.state_space
Kernel MAT-APP-1201; domain Q|C; request A:Mat,B:Mat,C:Mat,D:Mat; response controllability_rank,observability_rank,transfer_matrix,internal_stability_status.
Fixture/refusal: A=[−2],B=C=1,D0 ->1/(s+2), controllable/observable rank1, stable. A=diag(−1,1),B=(1,0),C=(1,0) transfer stable but internal unstable. Reject controllability from rankB alone.

### signal.rational_filter
Kernel MAT-APP-1202; domain Q; request denominator:Vec,numerator:Vec,input:Vec,prehistory optional; response output:Vec,transfer_function,causal_stability_status.
Fixture/refusal: y[n]=x[n]+(1/2)y[n−1], impulse1,1/2,1/4 stable pole1/2; y[n]=x[n]+y[n−1] unstable pole1; FIR moving average (x[n]+x[n−1])/2 stable. Reject circular convolution treated linear or canceled internal mode stability.

### transform.convolve_exp_poly
Kernel MAT-TRN-1201; domain R; request left:{poly:Poly,rate:Q},right:same; response causal_expression,transform_identity,ROC.
Fixture/refusal: e^{at}*e^{at}=t e^{at}H(t); e^{at}*e^{bt}=(e^{at}−e^{bt})/(a−b)H(t) a≠b; 1* t=t²/2. Reject missing support or a=b division0.

### complex.contour_rational
Kernel MAT-TRN-1202; domain C; request numerator:ComplexPoly,denominator:ComplexPoly,rectangle:Box,orientation:S; response exact_symbolic_integral,residue_and_root_count_certificate.
Fixture/refusal: ∮1/z CCW square around0 =2πi; ∮1/z²=0; ∮(z+1)/z²=2πi; rectangle excluding0 integral0; pole on edge undefined. Reject multiplying count by residue for repeated pole or wrong orientation.

### special.orthogonal_polynomial
Kernel MAT-TRN-1203; domain Q; request family:legendre|chebyshev_t|hermite_phys|laguerre,degree:N; response polynomial,recurrence_and_orthogonality_certificate.
Fixture/refusal: T3=4x³−3x; H2=4x²−2; L2=1−2x+x²/2. Legendre P2=(3x²−1)/2, norm²2/5. Reject probabilists Hermite convention mixed with physicists.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1203.rs
- crates/python/tests/mat_api_1203.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2239, MAT-API-2240, MAT-API-2241, MAT-API-2242, MAT-API-2243, MAT-API-2244, MAT-API-2245. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
