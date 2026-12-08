# MAT-API-0613 — Exact matrix, sparse, tensor and spectral routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-LIN-0301, MAT-LIN-0303, MAT-LIN-0501, MAT-LIN-0502, MAT-LIN-0703, MAT-LIN-0704, MAT-LIN-0701, MAT-LIN-0705. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Preserve shape and matrix domains. Existing matdet/matinv/matrref/matsolve and Python methods unchanged. New results expose certificates for complete affine systems, decompositions and exact selected algebraic spectra; numerical approximations separate.

## Individual operation contracts
### matrix.solve_certified
- Kernel prerequisites: MAT-LIN-0301.
- Admitted domain: Q.
- Arguments: A:Mat,b:Vec.
- Payload: empty witness|unique Vec|affine particular+basis,rank.
- Exact or independently derived acceptance key: [[1,2],[2,4]],b(3,6) affine (3,0)+t(-2,1).
- Negative/adversarial cases: omitted null direction.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### matrix.decompose_exact
- Kernel prerequisites: MAT-LIN-0303, MAT-LIN-0501, MAT-LIN-0502.
- Admitted domain: Q.
- Arguments: A:Mat,kind:LU|LDL|orthogonal_basis.
- Payload: factors,permutation?,rank,proof.
- Exact or independently derived acceptance key: [[4,2],[2,3]] LDL diag4,2.
- Negative/adversarial cases: non-SPD LDL false.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### matrix.spectrum_symmetric
- Kernel prerequisites: MAT-LIN-0703.
- Admitted domain: R.
- Arguments: A:Mat,width:Q optional.
- Payload: ordered eigenvalues:[Root],multiplicities,complete.
- Exact or independently derived acceptance key: [[2,1],[1,2]] eigenvalues1,3.
- Negative/adversarial cases: nonsymmetric.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### matrix.jordan_exponential
- Kernel prerequisites: MAT-LIN-0704.
- Admitted domain: Q|R.
- Arguments: A:Mat,variable:S.
- Payload: P:Mat,J:Mat,exponential matrix ExprResult,proof.
- Exact or independently derived acceptance key: [[2,1],[0,2]] e^(2t)[[1,t],[0,1]].
- Negative/adversarial cases: noncomplete rational spectrum.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### matrix.sparse_matvec
- Kernel prerequisites: MAT-LIN-0701.
- Admitted domain: Q.
- Arguments: shape:[N,N],triplets:[{row:N,col:N,value:Q}],x:Vec.
- Payload: canonical_CSR,value:Vec.
- Exact or independently derived acceptance key: (1,0,3) times(4,5) ->(0,12).
- Negative/adversarial cases: out-of-bounds index.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### tensor.contract
- Kernel prerequisites: MAT-LIN-0705.
- Admitted domain: Q.
- Arguments: left:{shape:[N],values:Vec},right:same,axes:[[N,N]].
- Payload: shape:[N],values:Vec.
- Exact or independently derived acceptance key: A[[1,2],[3,4]] contracted vector(1,0)->(1,3).
- Negative/adversarial cases: duplicate axes.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0613.rs (proposed path)
- crates/python/tests/mat_api_0613.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2062, MAT-API-2063, MAT-API-2064, MAT-API-2065, MAT-API-2066, MAT-API-2067. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
