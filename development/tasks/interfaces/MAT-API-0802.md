# MAT-API-0802 — Selected-field polynomial and complex algebraic routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ALG-0802, MAT-ALG-0803, MAT-ALG-0905, MAT-ALG-0906, MAT-SOL-0803, MAT-ALG-0904. Extended capability IDs: X-002, X-004, X-028, X-029. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### algebraic.field_polynomial_divrem
- Kernel dependency: MAT-ALG-0802. Domain: structured.
- Arguments: field:SelectedField,dividend:FieldPoly,divisor:FieldPoly.
- Result: quotient,remainder,identity.
- Positive fixture: in Q(sqrt2), (y²−2)/(y−sqrt2)=y+sqrt2.
- Adversarial/refusal fixture: mixed embeddings, zero divisor.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### algebraic.field_sturm
- Kernel dependency: MAT-ALG-0803. Domain: structured.
- Arguments: field:SelectedField,polynomial:FieldPoly,width:Q.
- Result: fiber_root_witnesses,counts,multiplicities.
- Positive fixture: positive sqrt2 embedding, y²−sqrt2 has two real roots.
- Adversarial/refusal fixture: abstract field with no real selection.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### algebraic.complex_equal
- Kernel dependency: MAT-ALG-0905. Domain: C.
- Arguments: left:ComplexRoot,right:ComplexRoot.
- Result: equal_or_distinct,gcd_and_rectangle_certificate.
- Positive fixture: i and −i distinct.
- Adversarial/refusal fixture: overlapping rectangles alone not equality.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### algebraic.complex_arithmetic
- Kernel dependency: MAT-ALG-0906. Domain: C.
- Arguments: operation:add|multiply|inverse,left:ComplexRoot,right:ComplexRoot optional.
- Result: selected_complex_root,resultant_and_selection.
- Positive fixture: i*i=−1, inverse i=−i.
- Adversarial/refusal fixture: inverse zero, wrong conjugate.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### equation.complex_exp_family
- Kernel dependency: MAT-SOL-0803, MAT-ALG-0905, MAT-ALG-0906. Domain: C.
- Arguments: frequency:Cq,numerator:ComplexPoly,denominator:ComplexPoly optional,variable:S.
- Result: integer_indexed_families,excluded_roots,completeness.
- Positive fixture: exp z=−1 -> iπ+2πik.
- Adversarial/refusal fixture: principal solution only, w=0 admitted.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### finite_field.square_free_extension
- Kernel dependency: MAT-ALG-0904. Domain: finite.
- Arguments: field:FiniteFieldSpec,polynomial:FieldPoly.
- Result: unit,square_free_factors,multiplicities.
- Positive fixture: F4,x²+α=(x+α²)² for α²=α+1.
- Adversarial/refusal fixture: inverse Frobenius omitted.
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
- crates/cli/tests/mat_api_0802.rs (proposed)
- crates/python/tests/mat_api_0802.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2118, MAT-API-2119, MAT-API-2120, MAT-API-2121, MAT-API-2122, MAT-API-2123. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
