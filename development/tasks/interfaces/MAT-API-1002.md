# MAT-API-1002 — Affine quantifier elimination, field and discrete arithmetic public parity

v1 | specification_drafted | issue #185 | high risk | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-SOL-1001, MAT-SOL-1002, MAT-ALG-1001, MAT-NTH-1001, MAT-NTH-1002, MAT-DIS-1001. Proposed routes only.

## Operation contracts
### sets.affine_project
- Kernel MAT-SOL-1001; domain Q.
- Request: variables:[S],constraints:[AffineRelation],eliminate:[S].
- Result: projected_constraints,projection_certificate,witness optional.
- Fixture keys and refusals: ∃y y>x ∧ y≤2 ->x<2; y≥x ∧ y≤x all x; y>x ∧ y≤x empty. Reject negative row scaling and open endpoint witness.

### sets.affine_quantifier_eliminate
- Kernel MAT-SOL-1002; domain R.
- Request: formula:BooleanAst,quantifiers:[Quantifier],variables:[S].
- Result: quantifier_free_formula_or_set,logic_and_projection_certificate.
- Fixture keys and refusals: ∀y∃z z>y true; ∃y∀z z≤y false; ∃y:(y<x and y>0) or y=2 all x. Reject swapped quantifiers, lost strictness.

### finite_field.factor_extension
- Kernel MAT-ALG-1001; domain finite.
- Request: field:FiniteFieldSpec,polynomial:FieldPoly.
- Result: unit,factors,multiplicities,irreducibility_certificates,unresolved_cofactor optional.
- Fixture keys and refusals: F4 α²=α+1, x²+x+1=(x+α)(x+α²); F2 x⁴+x²+1=(x²+x+1)². Reject incomplete product, wrong Frobenius, missing multiplicity.

### number_theory.modular_sqrt
- Kernel MAT-NTH-1001; domain Z.
- Request: value:Z,modulus:Z,prime_factor_certificate optional.
- Result: roots,completeness_or_unresolved,local_and_CRT_certificates.
- Fixture keys and refusals: a10,p13 roots6,7; a3,p7 none; a1,M15 roots1,4,11,14. Reject composite as prime and repeated factors.

### number_theory.gaussian_gcd
- Kernel MAT-NTH-1002; domain Z.
- Request: left:GaussianInteger,right:GaussianInteger.
- Result: gcd,bezout_left,bezout_right,division_trace.
- Fixture keys and refusals: gcd(2,1+i)=1+i; gcd(3,2+i)=1; (3+4i)/(1+i) rounded quotient4, remainder−1. Reject zero divisor and wrong unit scaling.

### graph.chromatic_number
- Kernel MAT-DIS-1001; domain structured.
- Request: vertex_count:N,edges:[[N,N]].
- Result: coloring,lower_bound,upper_bound,optimality_certificate optional.
- Fixture keys and refusals: K3=3,path3=2,C5=3; zero vertices convention0, nonempty edgeless1. Reject omitted branch, self-loop accepted, heuristic lower called proof.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). Review exact structured type grammar, domain, shape, witness provenance, guards, completeness, requested/achieved width. Reject extra/duplicate fields, malformed scalars, wrong domain, forged certificates and excess resource before allocation. Add shared Rust decoder/dispatcher, CLI stdin JSON and Python operation_json transport only; preserve legacy stable IDs. Charge single cumulative context. Compare full mathematical payload/status/guard/certificate across native Rust, CLI and installed Python tests for every positive and negative fixture, not formatting. Independent enclosure inclusion/error review, legacy regression, release artifact parity MAT-API-0622 and actual cargo fmt/check/clippy/test --workspace. No advertisement before verified kernel dependencies and independent mathematical review.

## Proposed ownership
- crates/frontend/src/operation.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/cli/src/operation.rs (proposed)
- crates/python/src/operation.rs (proposed)
- crates/cli/tests/mat_api_1002.rs (proposed)
- crates/python/tests/mat_api_1002.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2183, MAT-API-2184, MAT-API-2185, MAT-API-2186, MAT-API-2187, MAT-API-2188. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
