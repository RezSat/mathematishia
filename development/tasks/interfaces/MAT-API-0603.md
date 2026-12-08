# MAT-API-0603 — Polynomial factorization, finite fields and ordered ideal routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ALG-0211, MAT-ALG-0503, MAT-ALG-0204, MAT-ALG-0101, MAT-ALG-0102, MAT-ALG-0501, MAT-ALG-0602, MAT-ALG-0207, MAT-ALG-0502. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Use Poly and MVPoly ordered ring; retain content, leading scalar, factor multiplicities, irreducibility evidence and unresolved cofactors. Do not replace factor/sqfree/mvdivide/groebner legacy commands. FGLM requires verified zero-dimensional quotient and order; modular field coefficients integer strings plus prime modulus, reject composite.

## Individual operation contracts
### polynomial.factor_rational_complete
- Kernel prerequisites: MAT-ALG-0211, MAT-ALG-0503.
- Admitted domain: Q.
- Arguments: polynomial:Poly.
- Payload: unit:Q, factors:[{poly:Poly,multiplicity:N,irreducible_proof}], unresolved:[Poly].
- Exact or independently derived acceptance key: 6x²+5x+1=(2x+1)(3x+1) normalized unit/factors.
- Negative/adversarial cases: zero polynomial, incomplete search marked complete.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### polynomial.resultant
- Kernel prerequisites: MAT-ALG-0204.
- Admitted domain: Q.
- Arguments: left:Poly,right:Poly.
- Payload: value:Q, determinant certificate.
- Exact or independently derived acceptance key: Res(x−2,x−3)=−1.
- Negative/adversarial cases: different variable, zero convention.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### finite_field.factor
- Kernel prerequisites: MAT-ALG-0101, MAT-ALG-0102.
- Admitted domain: finite.
- Arguments: prime:Z,coefficients:[Z].
- Payload: unit:Z,factors:[{coefficients:[Z],multiplicity:N}],unresolved.
- Exact or independently derived acceptance key: over F3 x²−1=(x−1)(x+1).
- Negative/adversarial cases: p=4 invalid, wrong residue range.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### finite_field.extension_operation
- Kernel prerequisites: MAT-ALG-0501.
- Admitted domain: finite.
- Arguments: prime:Z,modulus:[Z],left:[Z],right:[Z],operator:S.
- Payload: residue:[Z], verified field context.
- Exact or independently derived acceptance key: F2[t]/(t²+t+1), t*t=t+1.
- Negative/adversarial cases: reducible modulus, inverse0.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### polynomial.groebner_ordered
- Kernel prerequisites: MAT-ALG-0602, MAT-ALG-0207.
- Admitted domain: Q.
- Arguments: variables:[S],order:S,generators:[MVPoly].
- Payload: basis:[MVPoly],ideal_equivalence_proof,pair_certificates.
- Exact or independently derived acceptance key: I=<x²−y,y²−1> verified reduced basis.
- Negative/adversarial cases: wrong order, omitted generator.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### polynomial.fglm
- Kernel prerequisites: MAT-ALG-0502.
- Admitted domain: Q.
- Arguments: verified_basis:[MVPoly],source_order:S,target_order:S,variables:[S].
- Payload: target_basis:[MVPoly], quotient_dim:N,ideal_proof.
- Exact or independently derived acceptance key: I=<x²,y²> dim4.
- Negative/adversarial cases: positive-dimensional, nonbasis input.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0603.rs (proposed path)
- crates/python/tests/mat_api_0603.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Dependency reconciliation (v2)
Additional mandatory verified prerequisites: MAT-ALG-0901. The later concrete algorithm supplies the missing operation; the earlier task does not by itself establish this capability. No readiness promotion.

## v3 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2006, MAT-API-2007, MAT-API-2008, MAT-API-2009, MAT-API-2010, MAT-API-2011. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
