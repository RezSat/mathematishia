# MAT-API-1103 — Special functions, certified numerical calculus and linear algebra — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-TRN-1101, MAT-TRN-1102, MAT-TRN-1103, MAT-TRN-1104, MAT-NUM-1101, MAT-NUM-1102, MAT-LIN-1101. Proposed operations only.

## Operation-level instructions
### special.hypergeometric_series
Kernel MAT-TRN-1101; domain C; request upper:Vec,lower:Vec,argument:Cq,width:Q; response complex_enclosure_or_exact,tail_certificate.
Fixture/refusal: 0F0(z)=exp z; 1F0(1;;z)=1/(1−z) for |z|<1; 2F1(−2,1;1;z)=(1−z)²; at z=0 value1 if admitted. Reject b0, nonterminating |z|≥1 p=q+1.

### special.hypergeometric_euler_real
Kernel MAT-TRN-1102; domain R; request a:Q,b:Q,c:Q,argument:Q,width:Q; response enclosure,normalization_and_tail_certificate.
Fixture/refusal: 2F1(1,1;2;z)=−ln(1−z)/z for z≠0,z<1, value1 at0; z=−1 gives ln2. a0 ->1. Reject c≤b, z≥1, using normalized F missing Γ(c).

### special.gamma_complex
Kernel MAT-TRN-1103; domain C; request argument:Cq,width:Q; response complex_enclosure_or_pole,integral_and_recurrence_certificate.
Fixture/refusal: Γ(1)=1,Γ(1/2)=√π,Γ(conj z)=conj Γ(z); Γ(1+i)=i Γ(i) by shift; Γ(−1) pole. Reject using |t^{ib}|≠1, pole division or claimed precision without tail.

### special.hurwitz_zeta
Kernel MAT-TRN-1104; domain C; request s:Cq,a:Q,width:Q; response complex_enclosure,tail_certificate.
Fixture/refusal: ζ(2,1)=ζ2; ζ(2,2)=ζ2−1; conjugate symmetry; σ≤1 unsupported not divergent for continued function. Reject complex exponent magnitude using τ or dropping tail.

### numeric.complex_ball_arithmetic
Kernel MAT-NUM-1101; domain C; request left:ComplexBall,right:ComplexBall optional,operation:add|multiply|inverse|divide,precision:N; response ball,error_and_accuracy_certificate.
Fixture/refusal: disk c=2,r=1/2 inverse center1/2 radius≤1/6; exact disk zero radius0; product of disks c=0,r=1 and d=0,s=2 radius2. Reject inverse disk containing0, downward radius rounding.

### numeric.adaptive_gauss
Kernel MAT-NUM-1102; domain R; request source:E,variable:S,interval:Interval,order:N,width:Q; response integral_enclosure,panel_and_error_certificates.
Fixture/refusal: polynomial x³ on[0,1] n2 exact1/4 in algebraic enclosure; sin x on[0,π/2] requires rational endpoint or separately certified endpoint extension; |x| crossing0 fallback split. Reject unproved derivative or missing node uncertainty.

### matrix.pseudoinverse_exact
Kernel MAT-LIN-1101; domain Q; request matrix:Mat,rhs:Vec optional; response pseudoinverse:Mat,least_norm_solution optional,penrose_certificate.
Fixture/refusal: A=[[1,1],[1,1]], A+=all1/4; A=[1,1], b=2 gives x=(1,1). Zero matrix shape reversed. Reject rank threshold, missing Penrose symmetry.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1103.rs
- crates/python/tests/mat_api_1103.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2212, MAT-API-2213, MAT-API-2214, MAT-API-2215, MAT-API-2216, MAT-API-2217, MAT-API-2218. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
