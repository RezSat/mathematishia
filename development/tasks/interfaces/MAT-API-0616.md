# MAT-API-0616 — Number theory, discrete structures and graph algorithm routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-NTH-0501, MAT-NTH-0301, MAT-ADV-0701, MAT-NTH-0701, MAT-ADV-0302, MAT-ADV-0303, MAT-DIS-0101, MAT-DIS-0102, MAT-DIS-0301, MAT-ADV-0401. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Exact integer strings and finite structure tables with explicit labels/index order. Certificates distinguish prime, composite, unresolved, graph path, flow and optimality. No cryptographic security claims.

## Individual operation contracts
### integer.factor_certified
- Kernel prerequisites: MAT-NTH-0501, MAT-NTH-0301.
- Admitted domain: Z.
- Arguments: n:Z.
- Payload: unit,prime_factors:[{p:Z,e:N,proof}],unresolved:Z?.
- Exact or independently derived acceptance key: 8051=83*97.
- Negative/adversarial cases: unresolved cofactor called prime.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### integer.smith_solve
- Kernel prerequisites: MAT-ADV-0701, MAT-NTH-0701.
- Admitted domain: Z.
- Arguments: A:[[Z]],b:[Z],modulus:Z optional.
- Payload: SNF U,D,V,integer_or_modular_family,count?.
- Exact or independently derived acceptance key: 2x≡4 mod6 x2,5.
- Negative/adversarial cases: nonunit division.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### finite.structure_check
- Kernel prerequisites: MAT-ADV-0302, MAT-ADV-0303.
- Admitted domain: finite.
- Arguments: addition:[[N]],multiplication:[[N]] optional,kind:group|ring|field|subgroup,subset:[N] optional.
- Payload: validity,failed_axiom witness,cosets?.
- Exact or independently derived acceptance key: Z/4 ring nonfield.
- Negative/adversarial cases: missing axiom.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### graph.shortest_flow
- Kernel prerequisites: MAT-DIS-0101, MAT-DIS-0102, MAT-DIS-0301.
- Admitted domain: structured.
- Arguments: vertices:[S],edges:[{from:N,to:N,weight:Q,capacity:Z optional}],query:shortest|flow|mst|topological,source:N optional,target:N optional.
- Payload: path/flow/tree/order or cycle,certificate.
- Exact or independently derived acceptance key: triangle weights1,2,3 MST3.
- Negative/adversarial cases: negative shortest-path edge outside scope.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### logic.propositional
- Kernel prerequisites: MAT-ADV-0401.
- Admitted domain: finite.
- Arguments: formula:Boolean AST,query:satisfiable|tautology|implication.
- Payload: truth,assignment or exhaustive proof.
- Exact or independently derived acceptance key: p∨¬p tautology.
- Negative/adversarial cases: partial enumeration unsat.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0616.rs (proposed path)
- crates/python/tests/mat_api_0616.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2080, MAT-API-2081, MAT-API-2082, MAT-API-2083, MAT-API-2084. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
