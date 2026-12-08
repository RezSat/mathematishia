# MAT-API-0803 — Quantified real sets, guarded multivariate rational arithmetic and nonlinear root boxes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-SOL-0801, MAT-SOL-0802, MAT-CAL-0801, MAT-NUM-0802. Extended capability IDs: X-003, X-005, X-013. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### sets.cad_bivariate_quantified
- Kernel dependency: MAT-SOL-0801, MAT-SOL-0802. Domain: R.
- Arguments: variables:[S,S],atoms:[PolynomialRelation],formula:BooleanAst,quantifier:exists|forall.
- Result: ordered_parameter_cells,lifted_sign_cells,result:Set.
- Positive fixture: exists y: y²+x=0 -> x<=0.
- Adversarial/refusal fixture: omit exceptional fiber, shared factor not normalized.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### rational.multivariate_arithmetic
- Kernel dependency: MAT-CAL-0801. Domain: Q.
- Arguments: operation:add|multiply|divide|differentiate|cancel|equal,left:MVRational,right:MVRational optional,variable:S optional.
- Result: normalized_fraction,source_guards,identity_certificate.
- Positive fixture: (x²−y²)/(x−y) -> x+y with x!=y.
- Adversarial/refusal fixture: drop original hole, sample-only identity.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### numeric.multivariate_root_box
- Kernel dependency: MAT-NUM-0802. Domain: R.
- Arguments: polynomials:[MVPoly],box:Box,center:Vec,inverse_candidate:Mat optional.
- Result: root_box,existence_uniqueness_or_unknown,contraction_certificate.
- Positive fixture: F=(x−1,y−2) gives singleton (1,2).
- Adversarial/refusal fixture: singular inverse, q>=1, noncontaining image.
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
- crates/cli/tests/mat_api_0803.rs (proposed)
- crates/python/tests/mat_api_0803.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2124, MAT-API-2125, MAT-API-2126. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
