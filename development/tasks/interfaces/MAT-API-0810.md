# MAT-API-0810 — Number theory, graph and finite-field linear algebra routes

v1 | specification_drafted | issue #185 | high risk | priority 76 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-ADV-0801, MAT-ADV-0802, MAT-NTH-0901, MAT-NTH-0902, MAT-DIS-0901, MAT-DIS-0902. Extended capability IDs: X-023, X-024, X-034, X-035, X-036. Owner manages implementation; no runtime capability advertisement at this stage.

## Shared adapter contract
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md) and [operation-drafts.json](../../contracts/operation-drafts.json). Reconcile current ProblemOperation stable IDs, existing problem/solution JSON and Python exceptions before touching public adapters. Add only the proposed versioned route, never replace existing commands. Implement one checked Rust decoder/dispatcher used by CLI stdin and Python operation_json; both transports only marshal data. Per operation, validate domain and shape, scalar normalization, source/proof witness provenance and size caps before kernel call. Additional structured type names below denote schemas to define from the corresponding mathematical task; they are not already implemented. Require explicit field names, tagged variants, index conventions, exact canonical rational encodings, closed finite enclosures versus mathematical sets, and no extra or duplicate JSON fields. Fail closed if any kernel dependency is unavailable. Do not dispatch to a weaker method and retain the stronger operation name.

## Operation specifications and independent fixture keys
### complex.cr_polynomial
- Kernel dependency: MAT-ADV-0801. Domain: C.
- Arguments: real_part:MVPoly,imag_part:MVPoly,variables:[S,S].
- Result: holomorphic_polynomial_or_counterexample,identity_proof.
- Positive fixture: z² -> derivative2z.
- Adversarial/refusal fixture: single-point CR check.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### finite_field.linear_solve
- Kernel dependency: MAT-ADV-0802. Domain: finite.
- Arguments: field:FiniteFieldSpec,matrix:FieldMatrix,rhs:FieldVector.
- Result: affine_solution_or_empty,rank_certificate.
- Positive fixture: F2 x+y=1 two solutions.
- Adversarial/refusal fixture: divide by zero pivot.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### finite_field.code_syndrome
- Kernel dependency: MAT-ADV-0802. Domain: finite.
- Arguments: field:FiniteFieldSpec,generator:FieldMatrix,parity_check:FieldMatrix,received:FieldVector,assume_at_most_one_error:B.
- Result: syndrome,conditional_decode_status.
- Positive fixture: binary repetition 101 ->111 under one-error assumption.
- Adversarial/refusal fixture: syndrome proves actual error count.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### number_theory.pell
- Kernel dependency: MAT-NTH-0901. Domain: Z.
- Arguments: D:Z,sign:plus|minus.
- Result: fundamental_solution_or_proved_none,period.
- Positive fixture: D2 plus(3,2),minus(1,1).
- Adversarial/refusal fixture: incomplete period treated none.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### number_theory.arithmetic_functions
- Kernel dependency: MAT-NTH-0902. Domain: Z.
- Arguments: n:Z,divisor_power:N,enumerate:B.
- Result: tau,sigma,phi,mu,divisors optional.
- Positive fixture: n12 tau6,sigma1=28,phi4,mu0.
- Adversarial/refusal fixture: partial prime factors.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### number_theory.prime_sieve
- Kernel dependency: MAT-NTH-0902. Domain: Z.
- Arguments: limit:N.
- Result: primes:[Z],sieve_certificate.
- Positive fixture: limit10 ->2,3,5,7.
- Adversarial/refusal fixture: overflow allocation.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### graph.bellman_ford
- Kernel dependency: MAT-DIS-0901. Domain: structured.
- Arguments: graph:WeightedGraph,source:N,target:N optional.
- Result: finite_distances_or_negative_infinity_or_unreachable,certificates.
- Positive fixture: s-a1,a-b−2,s-b3 ->d(b)=−1.
- Adversarial/refusal fixture: disconnected cycle affects source.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### graph.strong_components
- Kernel dependency: MAT-DIS-0902. Domain: structured.
- Arguments: graph:DirectedGraph.
- Result: partition,condensation_order,reachability_certificates.
- Positive fixture: a↔b,b→c ->{a,b},{c}.
- Adversarial/refusal fixture: missing maximality proof.
- Verify mathematical result against the kernel certificate, never infer correctness from display text or caller-provided proof. Encode exact/conditional/partial/unsupported/undefined/resource status distinctly. If a numeric width is requested, return actual achieved enclosure width and explicit target-not-met status.

### graph.bipartite_matching
- Kernel dependency: MAT-DIS-0902. Domain: structured.
- Arguments: left_count:N,right_count:N,edges:[[N,N]].
- Result: matching,minimum_vertex_cover.
- Positive fixture: a1,a2,b1 ->size2.
- Adversarial/refusal fixture: cover size differs.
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
- crates/cli/tests/mat_api_0810.rs (proposed)
- crates/python/tests/mat_api_0810.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2164, MAT-API-2165, MAT-API-2166, MAT-API-2167, MAT-API-2168, MAT-API-2169, MAT-API-2170, MAT-API-2171, MAT-API-2172. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
