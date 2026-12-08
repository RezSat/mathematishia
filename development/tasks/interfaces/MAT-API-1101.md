# MAT-API-1101 — Ideal operations and finite algebraic systems — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ALG-1101, MAT-ALG-1102, MAT-SOL-1101, MAT-ALG-1103, MAT-ALG-1104, MAT-LIN-1102. Proposed operations only.

## Operation-level instructions
### polynomial.ideal_saturate
Kernel MAT-ALG-1101; domain Q; request generators:[MVPoly],guard:MVPoly,variables:[S]; response saturated_basis,elimination_certificate,original_guard.
Fixture/refusal: I=<xy>,g=x -><y>; I=<x²>,g=x ->unit ideal; eliminate x from <x−y,y²−2> -><y²−2>. Do not assert x≠0 from saturated ideal alone. Reject wrong order, reused fresh name, omitted original guard.

### polynomial.zero_dimensional_radical
Kernel MAT-ALG-1102; domain Q; request generators:[MVPoly],variables:[S]; response radical_basis,trace_rank,nilpotence_certificate.
Fixture/refusal: I=<x²> B=(1,x), T=diag(2,0), radical<x>; I=<x²−1> T=diag(2,2) radical. I=<x²,y²> rank1 radical<x,y>. Reject trace matrix from unverified quotient or rank via tolerance.

### equation.zero_dimensional_rur
Kernel MAT-SOL-1101; domain R|C; request generators:[MVPoly],variables:[S],guards:[PolynomialRelation] optional; response univariate_polynomial,coordinate_polynomials,selected_root_tuples,completeness.
Fixture/refusal: I=<x²−2,y−x> d2, ℓ=x gives h=t²−2, x=y=t. I=<x²−1,y²−1>, ℓ=x alone rank2 fails, ℓ=x+2y separates four roots −3,−1,1,3. Reject rank-deficient form asserted complete; guards remove matching roots.

### polynomial.pseudo_divrem
Kernel MAT-ALG-1103; domain Z; request left:IntegerPoly,right:IntegerPoly; response scale:Z,quotient,remainder,primitive_gcd optional.
Fixture/refusal: A=x²+1,B=2x+1: c²A=(2x+1)(2x−1)+5. gcd(2x²−2,4x−4) monic x−1. Reject missing final c power, zero divisor or primitive content confused with integer gcd.

### matrix.modular_solve
Kernel MAT-ALG-1104; domain Q; request matrix:Mat,rhs:Vec; response solution:Vec,rank_and_reconstruction_certificate.
Fixture/refusal: M=[[2,1],[1,2]],v=(1,0) ->(2/3,−1/3), skip p3. M singular no modular full rank, fallback rank proof. Row denominator clearing tested. Reject candidate satisfying modular only.

### matrix.rational_canonical
Kernel MAT-LIN-1102; domain Q; request matrix:Mat; response invariant_factors,companion_blocks,smith_certificate.
Fixture/refusal: diag(2,2) invariant factors t−2,t−2; Jordan [[2,1],[0,2]] single (t−2)²; diag(2,3) single (t−2)(t−3). Reject nonconstant determinant of U or incorrect divisibility.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1101.rs
- crates/python/tests/mat_api_1101.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2197, MAT-API-2198, MAT-API-2199, MAT-API-2200, MAT-API-2201, MAT-API-2202. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
