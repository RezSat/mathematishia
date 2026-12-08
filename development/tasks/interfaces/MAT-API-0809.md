# MAT-API-0809 — Time-series, spectral statistics and resampling routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-STA-0804, MAT-STA-0903, MAT-STA-0702, MAT-STA-0705. Extended capability IDs: X-022, X-041. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### statistics.ar_forecast
- Kernel dependency: MAT-STA-0804. Domain: Q.
- Arguments: observations:Vec,coefficients:Vec,intercept:Q,horizon:N,innovation_variance:Q optional.
- Result: forecasts,variance,stationarity_status.
- Positive fixture: AR1 φ1/2,last4 ->2,1,1/2.
- Adversarial/refusal fixture: unit-circle uncertainty erased.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### statistics.autocovariance
- Kernel dependency: MAT-STA-0804. Domain: Q.
- Arguments: observations:Vec,lag:N,normalization:N|N_minus_lag.
- Result: autocovariance,autocorrelation_or_undefined.
- Positive fixture: constant observations γ0=0 correlation undefined.
- Adversarial/refusal fixture: zero variance divided.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### statistics.pca
- Kernel dependency: MAT-STA-0903. Domain: R.
- Arguments: observations:Mat,components:N,normalization:sample|population,width:Q.
- Result: covariance,eigenvalue_enclosures,loadings_or_subspaces,scores.
- Positive fixture: rows(−1,−1),(1,1) sample spectrum4,0.
- Adversarial/refusal fixture: unique repeated eigenvector claimed.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### probability.markov_finite
- Kernel dependency: MAT-STA-0702. Domain: Q.
- Arguments: transition:Mat,initial:Vec,steps:N.
- Result: distribution,stationary_solution_if_requested.
- Positive fixture: identity chain preserves initial state.
- Adversarial/refusal fixture: nonstochastic rows.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### statistics.bootstrap_reference
- Kernel dependency: MAT-STA-0705. Domain: structured.
- Arguments: observations:Vec,statistic:S,resamples:N,seed:Z.
- Result: sample_statistics,seed_and_method,approximation_status.
- Positive fixture: constant sample -> constant means.
- Adversarial/refusal fixture: random output falsely exact.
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
- crates/cli/tests/mat_api_0809.rs (proposed)
- crates/python/tests/mat_api_0809.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2159, MAT-API-2160, MAT-API-2161, MAT-API-2162, MAT-API-2163. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
