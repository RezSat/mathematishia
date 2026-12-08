# MAT-API-1302 — Symbolic recurrence and certified numerical/special functions — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-SER-1301, MAT-TRN-1301, MAT-TRN-1302, MAT-NUM-1301, MAT-NUM-1302, MAT-NUM-1303. Proposed operations only.

## Operation-level instructions
### series.creative_telescoping
Kernel MAT-SER-1301; domain Q; request summand:HypergeometricSpec,order:N,coefficient_degree:N,denominator:MVPoly optional; response recurrence_or_search_failed,rational_and_boundary_certificate.
Fixture/refusal: Σ C(n,k)=2^n recurrence S_(n+1)−2 S_n=0 with certificate from Pascal; Σ k C(n,k)=n2^(n−1) verify separately. Reject solution with all p_i=0, denominator zero at boundary not handled, search failure labeled nonexistence.

### special.hurwitz_zeta_accelerated
Kernel MAT-TRN-1301; domain R; request s:Q,a:Q,width:Q,order:N optional; response enclosure,euler_maclaurin_certificate.
Fixture/refusal: s2,a1 agrees ζ2; p1,N10 tail formula with positive B2 correction, rigorous remainder. Reject s1 pole and treating truncated asymptotic series exact.

### special.log_gamma_real
Kernel MAT-TRN-1302; domain R; request argument:Q,width:Q; response enclosure,shift_and_stirling_certificate.
Fixture/refusal: logΓ(1)=0, logΓ(2)=0, logΓ(1/2)=lnπ/2; y large first omitted B2 term positive. Reject x≤0 and unreviewed asymptotic bound.

### numeric.complex_elementary
Kernel MAT-NUM-1301; domain C; request function:exp|sin|cos|tan|power,argument:Cq,exponent:Cq optional,width:Q; response complex_enclosure,branch_and_accuracy_certificate.
Fixture/refusal: exp(iπ) symbolic identity only if π exact representation, Gaussian rational exp0=1; sin(i)=i sinh1; cos(i)=cosh1; principal (−1)^(1/2)=i; real rational-power convention distinct. Reject exp identity from approximate π, branch-cut midpoint.

### numeric.reverse_ad
Kernel MAT-NUM-1302; domain R|Q; request source:E,variables:[S],point:Vec; response value,gradient,forward_and_reverse_certificate.
Fixture/refusal: f=(x+y)^2, x1,y2 grad(6,6), shared subexpression correct; f=x*x derivative2x not x; f=1/x at0 undefined; sqrt0 value defined derivative not admitted. Reject lost adjoint contribution.

### numeric.integrate_box
Kernel MAT-NUM-1303; domain R; request source:E,variables:[S],box:Box,width:Q; response integral_enclosure,partition_and_domain_certificate.
Fixture/refusal: ∫_[0,1]^2 xy=1/4, ∫_[0,1]^3 1=1; degenerate side integral0 only if defined or explicit measure policy. f=1/(x−y) across diagonal unresolved not 0. Reject missing cell or midpoint sample used as bound.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1302.rs
- crates/python/tests/mat_api_1302.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2268, MAT-API-2269, MAT-API-2270, MAT-API-2271, MAT-API-2272, MAT-API-2273. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
