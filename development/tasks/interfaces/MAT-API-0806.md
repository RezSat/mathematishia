# MAT-API-0806 — Validated matrix spectral, interpolation and differentiation routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-LIN-0801, MAT-LIN-0802, MAT-LIN-0803, MAT-NUM-0803, MAT-NUM-0804, MAT-NUM-0901. Extended capability IDs: X-014, X-015, X-017, X-018, X-038. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### matrix.symmetric_spectral_count
- Kernel dependency: MAT-LIN-0801. Domain: Q.
- Arguments: matrix:Mat,threshold:Q.
- Result: below,equal,above,congruence_certificate.
- Positive fixture: diag(2,2,3),threshold2 ->0,2,1.
- Adversarial/refusal fixture: zero diagonal treated singular.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### matrix.spectral_residual
- Kernel dependency: MAT-LIN-0802. Domain: Q.
- Arguments: matrix:Mat,vector:Vec,eigenvalue:Q,cluster:Interval optional.
- Result: residual,eigenvalue_distance_bound,subspace_bound optional.
- Positive fixture: diag(1,3),v=(1,0),λ1 residual0.
- Adversarial/refusal fixture: zero vector, unproved unique cluster.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### matrix.exponential
- Kernel dependency: MAT-LIN-0803. Domain: R.
- Arguments: matrix:Mat,time:Q,width:Q.
- Result: matrix_enclosure,scaling_tail_squaring_certificate.
- Positive fixture: nilpotent [[0,1],[0,0]],t2 ->I+2A.
- Adversarial/refusal fixture: elementwise exponential.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### numeric.cubic_spline
- Kernel dependency: MAT-NUM-0803. Domain: Q.
- Arguments: nodes:Vec,values:Vec.
- Result: piecewise_cubics,join_and_boundary_proof.
- Positive fixture: (0,0),(1,1),(2,0) natural middle curvature−3.
- Adversarial/refusal fixture: duplicate nodes, extrapolation.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### numeric.gauss_legendre
- Kernel dependency: MAT-NUM-0804. Domain: R.
- Arguments: order:N,interval:Interval,integrand:E optional,derivative_bound:Q optional.
- Result: nodes,weights,exact_or_enclosed_integral,error_certificate optional.
- Positive fixture: n2 nodes ±1/sqrt3 weights1 on [-1,1].
- Adversarial/refusal fixture: missing scaling or unproved bound.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### numeric.forward_ad
- Kernel dependency: MAT-NUM-0901. Domain: R.
- Arguments: expression:E,variables:[S],point:Vec,order:N.
- Result: value,gradient,Hessian optional,guards.
- Positive fixture: x²y at(2,3) grad(12,4).
- Adversarial/refusal fixture: undefined derivative at sqrt0.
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
- crates/cli/tests/mat_api_0806.rs (proposed)
- crates/python/tests/mat_api_0806.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2142, MAT-API-2143, MAT-API-2144, MAT-API-2145, MAT-API-2146, MAT-API-2147. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
