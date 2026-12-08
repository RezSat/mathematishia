# MAT-API-0808 — Inference, distributions and exact probability model routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-STA-0801, MAT-STA-0802, MAT-STA-0803, MAT-STA-0901, MAT-STA-0902. Extended capability IDs: X-019, X-020, X-021, X-039, X-040. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### statistics.rank_correlation
- Kernel dependency: MAT-STA-0801. Domain: Q.
- Arguments: left:Vec,right:Vec,kind:spearman|kendall_tau_b.
- Result: correlation,rank_or_pair_certificate.
- Positive fixture: [1,2,3],[3,2,1] ->−1.
- Adversarial/refusal fixture: constant rank undefined.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### statistics.permutation_exact
- Kernel dependency: MAT-STA-0801. Domain: Q.
- Arguments: left:Vec,right:Vec,statistic:S,alternative:S,exchangeability:B.
- Result: p_value:Q,enumeration_count,model.
- Positive fixture: perfect n3 two-sided p1/3.
- Adversarial/refusal fixture: ties not counted by index.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### probability.beta_binomial_posterior
- Kernel dependency: MAT-STA-0802. Domain: Q.
- Arguments: a:Q,b:Q,successes:N,trials:N,predictive_trials:N.
- Result: posterior_parameters,moments,predictive_pmf.
- Positive fixture: Beta(1,1),3/4 ->Beta(4,2),mean2/3.
- Adversarial/refusal fixture: credible interval called frequentist coverage.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### statistics.kaplan_meier
- Kernel dependency: MAT-STA-0803. Domain: Q.
- Arguments: observations:[{time:Q,event:B}],horizon:Q optional.
- Result: survival_steps,risk_sets,median,restricted_mean,variance_status.
- Positive fixture: event1,censor2,event3 ->S2/3 then0.
- Adversarial/refusal fixture: censor treated as death.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### probability.continuous_family
- Kernel dependency: MAT-STA-0901. Domain: R.
- Arguments: family:gamma|beta|weibull|lognormal,parameters:Vec,quantity:cdf|survival|density|quantile|moments,argument:Q optional,width:Q.
- Result: symbolic_or_enclosed_value,support,tail_status.
- Positive fixture: Weibull shape1 scale2 equals Exp rate1/2.
- Adversarial/refusal fixture: rate/scale mismatch.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### probability.multinomial
- Kernel dependency: MAT-STA-0902. Domain: Q.
- Arguments: probabilities:Vec,counts:[N].
- Result: mass,means,covariance.
- Positive fixture: p=(1/2,1/2),counts1,1 ->mass1/2.
- Adversarial/refusal fixture: counts mismatch, negative mass.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### probability.dirichlet_multinomial
- Kernel dependency: MAT-STA-0902. Domain: Q.
- Arguments: alpha:Vec,observed:[N],predictive:[N].
- Result: posterior,predictive_mass.
- Positive fixture: α=(1,1),observed0,0,predictive1,1 ->1/3.
- Adversarial/refusal fixture: α<=0.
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
- crates/cli/tests/mat_api_0808.rs (proposed)
- crates/python/tests/mat_api_0808.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2152, MAT-API-2153, MAT-API-2154, MAT-API-2155, MAT-API-2156, MAT-API-2157, MAT-API-2158. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
