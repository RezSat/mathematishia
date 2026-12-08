# MAT-API-1201 — Exact arithmetic, polynomial scaling, guarded rewriting and quantified sets — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ARI-1201, MAT-ALG-1201, MAT-ALG-1202, MAT-SEM-1201, MAT-SEM-1202, MAT-SOL-1201. Proposed operations only.

## Operation-level instructions
### arithmetic.rational_checked
Kernel MAT-ARI-1201; domain Q; request left:Q,right:Q,operation:add|subtract|multiply|divide; response canonical:Q,checked_resource_status.
Fixture/refusal: (2/3)+(5/6)=3/2; (large M/3)*(3/M)=1 even when uncancelled product would exceed intermediate cap (M coprime3). 1/6+1/15=7/30; 1/2−1/2=0/1. Reject zero denominator, false predicted resource success.

### polynomial.multipoint
Kernel MAT-ALG-1201; domain Q; request nodes:Vec,polynomial:Poly optional,values:Vec optional,mode:evaluate|interpolate; response values_or_polynomial,product_tree_certificate.
Fixture/refusal: nodes−1,0,2, P=t²+1 ->2,1,5; interpolation yields P. Single node returns constant; duplicate nodes conflicting invalid; reject root product missing factor.

### polynomial.gcd_modular
Kernel MAT-ALG-1202; domain Q; request left:Poly,right:Poly; response gcd,division_and_modular_degree_certificate.
Fixture/refusal: A=(x−1)(x+2),B=(x−1)(x+4): g=x−1; bad p2 makes cofactors equal mod2 but p3 separates. A=x²−1,B=x²+1 mod2 gcd degree2, mod3 degree0 -> gcd1. Reject prime dividing leading coefficient or CRT mixes degrees.

### expression.rational_power
Kernel MAT-SEM-1201; domain R; request base:Q_or_E,exponent:Q,assumptions optional; response exact_or_conditional_value,domain_and_root_certificate.
Fixture/refusal: (-8)^(1/3)=−2 real; (-8)^(2/3)=4; (-8)^(1/2) undefined R; (x²)^(1/2)=|x|. (−1)^2 then ^(1/2)=1 versus (−1)^1=−1; reject general power composition.

### expression.simplify_verified
Kernel MAT-SEM-1202; domain R|Q; request source:E,strategy:S,assumptions optional,max_states:N; response expression,conditions,checked_rewrite_path,search_status.
Fixture/refusal: (x²−1)/(x−1) simplifies x+1 with x≠1; sin²x+cos²x ->1 if verified; sqrt(x²) not x without x≥0. Cyclic inverse rules terminate by visited set. Reject dropped guard, arbitrary complexity-based equality.

### sets.semialgebraic_affine_last
Kernel MAT-SOL-1201; domain R; request variables:[S,S,S],formula:BooleanAst,quantifiers:[Quantifier]; response parameter_set,sign_case_and_projection_certificate.
Fixture/refusal: ∃y∃z: y>x,z>y,z<0 ->x<0; ∃z:xz=1 ->x≠0 (y unused); ∃y∃z: y²=x,z>0,z≤y ->x>0. Reject multiplication by unknown coefficient sign or dropped a=0 case.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1201.rs
- crates/python/tests/mat_api_1201.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2227, MAT-API-2228, MAT-API-2229, MAT-API-2230, MAT-API-2231, MAT-API-2232. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
