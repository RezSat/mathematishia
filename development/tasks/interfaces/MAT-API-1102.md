# MAT-API-1102 — Differential towers, symbolic summation and holonomic functions — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-CAL-1101, MAT-CAL-1102, MAT-CAL-1103, MAT-SER-1101, MAT-SER-1102, MAT-SER-1103, MAT-ODE-1101, MAT-ODE-1102, MAT-ODE-1103. Proposed operations only.

## Operation-level instructions
### calculus.rational_primitive_decide
Kernel MAT-CAL-1101; domain Q; request numerator:Poly,denominator:Poly; response rational_primitive_or_proved_no_rational_primitive,hermite_certificate.
Fixture/refusal: 1/x no rational primitive but elementary ln|x|; 1/x² ->−1/x; 2x/(x²+1) no rational primitive; derivative of x/(x²+1) rational yes. Reject incomplete Hermite as no.

### calculus.log_tower_polynomial_primitive
Kernel MAT-CAL-1102; domain R; request coefficients:[RationalPoly],variable:S; response primitive_or_no_polynomial_ansatz,linear_and_derivative_certificate.
Fixture/refusal: ∫(ln x)/x=(ln x)²/2; ∫ln x=x ln x−x; ∫ln x/(x−1) generally no rational-coefficient polynomial ansatz, can demonstrate residual at x1 in top coefficient. Reject picking arbitrary constant prematurely or classifying no ansatz as nonelementary.

### calculus.integrate_exponential_laurent
Kernel MAT-CAL-1103; domain R; request exponent:Poly,terms:[{power:Z,coefficient:RationalPoly}]; response primitive,residual,elementarity_status,certificate.
Fixture/refusal: e^x+e^-x ->e^x−e^-x; x e^x+1/x ->(x−1)e^x+ln|x|; e^(-x²)+e^(x²) requires both coefficient decisions, cannot cancel different powers. Reject missing negative powers or unsupported residual marked zero.

### series.rational_antidifference
Kernel MAT-SER-1101; domain Q; request summand:RationalPoly; response antidifference_or_proved_none,orbit_certificate.
Fixture/refusal: 1/k−1/(k+1)=Δ(−1/k); 1/k no rational antidifference (orbit sum1). 1/(k−1/2)^2−1/(k+1/2)^2 telescopes. Reject orbit grouping by approximate fractional part or omitted pole.

### series.euler_maclaurin
Kernel MAT-SER-1102; domain R; request source:E,variable:S,lower:Z,upper:Z,order:N,width:Q; response exact_or_enclosure,derivative_and_remainder_certificate.
Fixture/refusal: B2=1/6,B4=−1/30; sum k²1..3=14 with p2 exact; constant f sum b−a+1; a=b f(a). Reject B1 sign, missing endpoints, unproven derivative bound.

### series.pade
Kernel MAT-SER-1103; domain Q; request coefficients:Vec,numerator_degree:N,denominator_degree:N; response rational_approximation,formal_order,linear_certificate.
Fixture/refusal: exp coefficients 1,1,1/2 [1/1] ->(1+x/2)/(1−x/2); [0/1] of series x has inconsistency since constant0 and x coeff1. 1/(1−x) recovers exact rational generating function if separately known. Reject claim global error from residual.

### ode.operator_compose
Kernel MAT-ODE-1101; domain structured; request left:DifferentialOperator,right:DifferentialOperator,operation:compose|right_divrem|right_gcd; response operator_or_quotient_remainder,identity_certificate.
Fixture/refusal: D*x=xD+1, xD*D=xD²; D²*x=xD²+2D. (D²−1) right divisible by D−1 with quotient D+1. Reject swapping composition order, dividing zero.

### ode.holonomic_closure
Kernel MAT-ODE-1102; domain structured; request left:HolonomicSpec,right:HolonomicSpec optional,operation:sum|product|differentiate|integrate,initial_point:Q; response annihilator,state_system,initial_jet,certificate.
Fixture/refusal: sin x+cos x annihilated by D²+1 (if redundant state produces higher annihilator acceptable verified); exp x*exp(2x) annihilated D−3; sin²x by D³+4D, initial0,0,2. Reject treating any solution of annihilator as selected function without initial data.

### ode.holonomic_transport
Kernel MAT-ODE-1103; domain R; request system:[[RationalPoly]],initial:Box,start:Q,end:Q,width:Q; response endpoint:Box,tubes,remainder_certificates,accuracy.
Fixture/refusal: Y'=Y,Y0=1 continuation includes exp1; Y'=Y/(1−x), from0 to1/2 includes2, cannot cross1. Constant zero remains zero. Reject radius with pole inside, tail ignoring initial uncertainty.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1102.rs
- crates/python/tests/mat_api_1102.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2203, MAT-API-2204, MAT-API-2205, MAT-API-2206, MAT-API-2207, MAT-API-2208, MAT-API-2209, MAT-API-2210, MAT-API-2211. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
