# MAT-API-0805 — Certified special functions, analytic series and discrete transforms

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-SER-0801, MAT-TRN-0801, MAT-TRN-0802, MAT-TRN-0803, MAT-TRN-0804, MAT-NUM-0801, MAT-SER-0901. Extended capability IDs: X-007, X-008, X-009, X-010, X-011, X-012, X-032. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### series.rational_radius
- Kernel dependency: MAT-SER-0801. Domain: C.
- Arguments: function:RationalPoly,order:N,evaluation_radius:Q optional.
- Result: radius_or_bound,formal_coefficients,remainder_certificate.
- Positive fixture: 1/(1+x²) radius1.
- Adversarial/refusal fixture: ignore complex poles.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### special.zeta_integer
- Kernel dependency: MAT-TRN-0801. Domain: R.
- Arguments: order:N,width:Q.
- Result: enclosure,tail_bound.
- Positive fixture: ζ2 between partial sum+1/(N+1) and partial sum+1/N.
- Adversarial/refusal fixture: order1 divergent.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### special.polylog_real_series
- Kernel dependency: MAT-TRN-0801. Domain: R.
- Arguments: order:N,argument:Q,width:Q.
- Result: enclosure,tail_bound.
- Positive fixture: Li1(1/2)=ln2.
- Adversarial/refusal fixture: outside convergence disk.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### special.bessel_j_integer
- Kernel dependency: MAT-TRN-0802. Domain: R.
- Arguments: order:N,argument:Q,width:Q.
- Result: enclosure,tail_bound.
- Positive fixture: J0(0)=1,J1(0)=0.
- Adversarial/refusal fixture: incorrect recurrence.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### special.airy_real
- Kernel dependency: MAT-TRN-0803. Domain: R.
- Arguments: kind:Ai|Bi,argument:Q,width:Q.
- Result: enclosure,normalization_and_series_bound.
- Positive fixture: Bi(0)=sqrt3 Ai(0).
- Adversarial/refusal fixture: unverified gamma normalization.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### special.elliptic_complete
- Kernel dependency: MAT-TRN-0804. Domain: R.
- Arguments: kind:K|E,parameter:Q,width:Q.
- Result: enclosure_or_divergence,tail_bound.
- Positive fixture: K(0)=E(0)=π/2,E(1)=1.
- Adversarial/refusal fixture: modulus confused with parameter.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### special.lambert_w_real
- Kernel dependency: MAT-NUM-0801. Domain: R.
- Arguments: argument:Q,branch:principal|lower,width:Q.
- Result: root_enclosure_or_empty,branch_proof.
- Positive fixture: W0(0)=0, z=−1/4 two branches.
- Adversarial/refusal fixture: lower branch at0 finite.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### transform.dft
- Kernel dependency: MAT-SER-0901. Domain: C.
- Arguments: values:[Cq],inverse:B,width:Q.
- Result: exact_or_enclosed_values,twiddle_and_error_certificate.
- Positive fixture: DFT4(0,1,0,0)=(1,−i,−1,i).
- Adversarial/refusal fixture: wrong sign, missing inverse scaling.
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
- crates/cli/tests/mat_api_0805.rs (proposed)
- crates/python/tests/mat_api_0805.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2134, MAT-API-2135, MAT-API-2136, MAT-API-2137, MAT-API-2138, MAT-API-2139, MAT-API-2140, MAT-API-2141. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
