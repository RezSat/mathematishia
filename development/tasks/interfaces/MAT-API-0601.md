# MAT-API-0601 — Versioned shared operation decoder, registry and cross-interface fixture harness

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0301, MAT-IO-0303, MAT-SEM-0201. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Implement the additive envelope and type grammar from shared contract, with strict byte/depth/token/shape preflight before mathematical allocation. Define typed request enum and operation registry descriptor {id,allowed_domains,argument_schema,result_schema,handler,capability_status}; registered handler returns checked kernel result, not raw JSON. Decoder rejects duplicate keys, unknown keys, scalar noncanonicality per admission, missing/extra args and unknown version. Use one exact rational operation already integrated (legacy exact polynomial evaluate) as reference new route, not new mathematics. Verify request source binding through frontend source/scalar and exact polynomial conversion. Implement one CLI stdin command and one Python Rust-backed operation_json, keep legacy errors unchanged. Add shared JSON fixture loader with stable IDs, semantic comparisons and per-operation skip ONLY when clearly unadvertised; unsupported fixture never counted solved. Source anchors ProblemOperation::stable_id, ProblemStatement, ProblemRequest, Encoder::rational, Python exceptions. Propose schema review before coding. No new serialization dependency without license/security approval; use bounded parser or approved existing dependency.

## Individual operation contracts
### polynomial.evaluate_exact
- Kernel prerequisites: MAT-SEM-0201.
- Admitted domain: Q.
- Arguments: polynomial:Poly, at:Q.
- Payload: value:Q, checked exact evaluation.
- Exact or independently derived acceptance key: p=1/2+x² at1/2 ->3/4.
- Negative/adversarial cases: wrong variable, source with retained restrictions cannot silently discard, malformed coefficient, cap.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- development/contracts/operation-wire-draft.md (proposed path)
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/src/lib.rs (existing at pinned tree)
- crates/python/src/lib.rs (existing at pinned tree)
- tests/problem_corpus/operation_v1.jsonl (proposed path)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
