# MAT-API-0801 — Advanced polynomial, lattice and modular arithmetic routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ALG-0801, MAT-ALG-0901, MAT-ALG-0902, MAT-ALG-0603, MAT-ALG-0604, MAT-ALG-0903, MAT-ALG-0907. Extended capability IDs: X-001, X-026, X-027, X-033. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### polynomial.factor_bivariate_kronecker
- Kernel dependency: MAT-ALG-0801. Domain: Q.
- Arguments: polynomial:MVPoly,order:S.
- Result: unit,factors,multiplicities,complete_enumeration_certificate.
- Positive fixture: x²−y² factors x−y,x+y.
- Adversarial/refusal fixture: noninjective embedding, unresolved univariate factors.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### polynomial.f4_basis
- Kernel dependency: MAT-ALG-0901, MAT-ALG-0902, MAT-ALG-0603. Domain: Q.
- Arguments: generators:[MVPoly],order:S,variables:[S].
- Result: reduced_basis,ideal_membership_both_directions,pair_reductions.
- Positive fixture: I=<x²−y,xy−1>,lex gives x−y²,y³−1.
- Adversarial/refusal fixture: incorrect order, skipped S pair.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### lattice.lll
- Kernel dependency: MAT-ALG-0604. Domain: Z.
- Arguments: basis:[[Z]],delta:Q.
- Result: reduced_basis,unimodular_transform,Gram_certificate.
- Positive fixture: identity basis unchanged with delta=3/4.
- Adversarial/refusal fixture: rank deficient input, delta outside admitted range.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### integer.rational_reconstruct
- Kernel dependency: MAT-ALG-0903. Domain: Z.
- Arguments: modulus:Z,residue:Z,numerator_bound:Z,denominator_bound:Z.
- Result: unique Q or proved none or unresolved,congruence_certificate.
- Positive fixture: M101,r34,A5,B5 ->1/3.
- Adversarial/refusal fixture: 2AB>=M, nonunit denominator.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### polynomial.ntt_convolve
- Kernel dependency: MAT-ALG-0907. Domain: Z.
- Arguments: left:[Z],right:[Z].
- Result: coefficients:[Z],prime_root_and_CRT_certificate.
- Positive fixture: [1,2]*[3,4]=[3,10,8].
- Adversarial/refusal fixture: root wrong order, insufficient CRT product.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

## Implementation and acceptance
1. Define strict tagged request/result schema for each route; use checked bounded constructors and preserve every original condition, variable/coordinate order and selected embedding. Use decimal strings for integer mathematical scalars and existing rational object format. No JSON float as exact input.
2. Register only after actual verified dependency integration. Dispatch through the shared evaluation context; charge one cumulative work budget and honor lower-only caller limits. Do not run a second independent solver in CLI/Python. Return stable typed diagnostics with source information when available.
3. Add native Rust fixture test and exact equivalent CLI and Python tests for every listed positive and negative case; compare normalized full mathematical payload, statuses, guards and certificate metadata, not stdout formatting. For enclosing results independently check mathematical inclusion, width and error claims rather than requiring identical approximate decimals. Include malformed/oversized inputs, wrong domain, forged witness and omitted certificate cases. Include round-trip and legacy compatibility tests.
4. Update actual public reference and capability registration only after tests pass. Run fmt/check/clippy/test --workspace, CLI integration and actual Python test suite against built extension, and release artifact parity per MAT-API-0622. Record actual commands, results and skipped checks. Independent mathematical review and source reconciliation remain mandatory.

## Proposed ownership
- crates/frontend/src/operation.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/cli/src/operation.rs (proposed)
- crates/python/src/operation.rs (proposed)
- crates/cli/tests/mat_api_0801.rs (proposed)
- crates/python/tests/mat_api_0801.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2113, MAT-API-2114, MAT-API-2115, MAT-API-2116, MAT-API-2117. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
