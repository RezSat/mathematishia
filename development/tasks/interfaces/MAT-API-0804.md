# MAT-API-0804 — Elementary integration decisions and differential tower routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-CAL-0802, MAT-CAL-0803, MAT-CAL-0804, MAT-CAL-0901, MAT-CAL-0601, MAT-CAL-0902, MAT-CAL-0903, MAT-CAL-0904. Extended capability IDs: X-006, X-030, X-031. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### calculus.integrate_log_power
- Kernel dependency: MAT-CAL-0802. Domain: R.
- Arguments: power_x:Z,power_log:N,affine:[Q,Q] optional,variable:S.
- Result: primitive:ExprResult,derivative_certificate.
- Positive fixture: integral ln x=x ln x−x.
- Adversarial/refusal fixture: x<=0, m=−1 mishandled.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### calculus.integrate_rational_exp
- Kernel dependency: MAT-CAL-0803. Domain: R.
- Arguments: rational:RationalPoly,slope:Q,offset:Q,variable:S.
- Result: primitive_or_residual,source_guard,chain_proof.
- Positive fixture: exp x/(1+exp x) -> ln(1+exp x).
- Adversarial/refusal fixture: zero slope mishandled, lost denominator restriction.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### calculus.integrate_rational_trig
- Kernel dependency: MAT-CAL-0804. Domain: R.
- Arguments: rational_trig:TrigRational,variable:S,chart_index:Z.
- Result: chart_local_primitive,original_guards,chart_restrictions.
- Positive fixture: 1/(1+cos x) -> tan(x/2).
- Adversarial/refusal fixture: odd π automatically treated as original singularity.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### calculus.integrate_exponential_liouville
- Kernel dependency: MAT-CAL-0901, MAT-CAL-0601. Domain: R.
- Arguments: rational:RationalPoly,exponent:Poly.
- Result: elementary_primitive|proved_non_elementary|unresolved,certificate.
- Positive fixture: 2x exp(x²) -> exp(x²); exp(−x²) nonelementary only with theorem gate.
- Adversarial/refusal fixture: resource failure classified nonelementary.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### calculus.differential_tower_derivative
- Kernel dependency: MAT-CAL-0902. Domain: structured.
- Arguments: tower:TowerSpec,element:TowerRational.
- Result: derivative:TowerRational,formal_or_semantic_tag.
- Positive fixture: D(x exp x)=(x+1)exp x.
- Adversarial/refusal fixture: unverified algebraic independence.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### calculus.differential_hermite
- Kernel dependency: MAT-CAL-0903. Domain: structured.
- Arguments: tower:TowerSpec,numerator:TowerPoly,normal_factor:TowerPoly,power:N.
- Result: rational_derivative_part,residual,identity.
- Positive fixture: 1/(t−1)² with Dt=t reduces to D(−1/(t−1))−1/(t−1).
- Adversarial/refusal fixture: special factor inverted.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### calculus.named_primitive
- Kernel dependency: MAT-CAL-0904. Domain: R.
- Arguments: integrand:E,variable:S.
- Result: named_primitive:ExprResult,elementarity_status,derivative_proof.
- Positive fixture: exp(−x²) -> sqrtπ erf(x)/2.
- Adversarial/refusal fixture: unregistered function, Ei at zero.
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
- crates/cli/tests/mat_api_0804.rs (proposed)
- crates/python/tests/mat_api_0804.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2127, MAT-API-2128, MAT-API-2129, MAT-API-2130, MAT-API-2131, MAT-API-2132, MAT-API-2133. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
