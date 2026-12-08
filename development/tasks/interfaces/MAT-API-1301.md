# MAT-API-1301 — Bivariate factors, algebraic branches and radical integration — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ALG-1301, MAT-ALG-1302, MAT-SOL-1301, MAT-CAL-1301, MAT-CAL-1302, MAT-CAL-1303. Proposed operations only.

## Operation-level instructions
### polynomial.factor_bivariate_hensel
Kernel MAT-ALG-1301; domain Q; request polynomial:MVPoly,variables:[S,S]; response factors,irreducibility_or_unresolved,specialization_lift_certificate.
Fixture/refusal: F=(x+y+1)(x−y+2), at y0=0 coprime x+1,x+2 lift exact. F=x²−y, specialize y0=1 gives x±1 but finite lift not exact product, irreducible monic by exhaustive subset. F=x²−y² at y0=0 repeated reject specialization, y0=1 splits. Reject monic false, omitted mask or ignoring higher-degree product residual.

### series.implicit_algebraic_branch
Kernel MAT-ALG-1302; domain Q|R; request equation:MVPoly,point:Vec_or_Root,order:N; response coefficients,formal_residual,regularity_certificate.
Fixture/refusal: F=y²−(1+x), x0=0,y0=1 ->1+x/2−x²/8+x³/16; negative branch signs opposite. F=y²−x at0,0 singular unsupported. F=y−x² exact finite jet. Reject wrong branch or unproved F_y.

### equation.radical_lifted
Kernel MAT-SOL-1301; domain R; request source:E,variable:S,relation:S; response solution:Set,lifted_constraints,domain_and_completeness_certificate.
Fixture/refusal: sqrt(x+1)=x -> x=(1+sqrt5)/2 only, negative conjugate violates x≥0; sqrt(x²)=x ->x≥0; sqrt(x)=−1 empty; sqrt(x)/x=0 excludes x0. Reject extraneous root from squaring or dropped denominator.

### calculus.quadratic_radical_integral
Kernel MAT-CAL-1301; domain R; request kind:circle|plus|minus,scale:Q,power:sqrt|reciprocal_sqrt,affine:[Q,Q] optional; response primitive:ExprResult,component_guards,derivative_certificate.
Fixture/refusal: ∫dx/√(4−x²)=asin(x/2); ∫√(x²+1)=(x√(x²+1)+ln(x+√(x²+1)))/2; negative outer interval ln|x+√(x²−1)| derivative positive. Reject acosh wrong negative sign or missing affine scale.

### calculus.improper_algebraic
Kernel MAT-CAL-1302; domain R; request interval:Interval,left_exponent:Q,right_exponent:Q,rational:RationalPoly,width:Q; response convergence_status,value_enclosure_or_divergence_certificate.
Fixture/refusal: ∫0^1 x^-1/2=2, ∫0^1 x^-1 diverges; x^-2*x³ ->x effective exponent1, integral1/2, original endpoint excluded. ∫0^1 [x(1−x)]^-1/2=π (beta). Reject missing tail, cancellation of opposite divergent sides.

### calculus.conic_rationalization
Kernel MAT-CAL-1303; domain R; request radicand:Poly,rational_in_xy:MVRational,point:Vec,chart_interval:Interval; response rational_substitution,guarded_primitive_or_definite_value,chart_certificate.
Fixture/refusal: q=1−x² point(0,1), x=−2t/(1+t²),y=(1−t²)/(1+t²), on t∈[−1,0] x from1 to0, reversed interval correctly; ∫0^1 dx/√(1−x²)=π/2 (endpoint improper, use limit gate). q=x²+1 point(0,1), x=−2t/(t²−1). Reject spurious conic branch y<0 or chart pole.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1301.rs
- crates/python/tests/mat_api_1301.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2262, MAT-API-2263, MAT-API-2264, MAT-API-2265, MAT-API-2266, MAT-API-2267. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
