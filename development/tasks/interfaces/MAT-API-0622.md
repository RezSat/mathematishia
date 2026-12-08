# MAT-API-0622 — Installed artifact operation-parity release acceptance

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-REL-0002, MAT-REL-0006, MAT-REL-0008, MAT-REL-0009. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
For each reviewed advertised operation in operation-drafts.json, run canonical semantic fixtures against native Rust test harness, installed CLI binary and installed Python wheel across supported platform/Python release matrix. Manifest {operation,fixture_ids,kernel_commit,CLI_version,Python_version,platform,expected_status,actual_status,pass/fail} derived from actual runs. Require same exact scalar/guard/status/precision semantics and no unavailable routes advertised. Do not fail release merely for proposed unimplemented operation not advertised; fail if claim mismatches actual. Include malformed/resource/certificate mutation cases, accessible textual diagnostics and examples. Existing release candidate scripts reused, no publishing or deployment. Security: validate bounded input before allocation, no arbitrary command eval, no credentials in fixture logs. Release thresholds measured from actual executed corpus; no fabricated output.



## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- scripts/release/test_wheel.py (existing at pinned tree)
- scripts/release/test_version.py (existing at pinned tree)
- development/verification/operation-parity-release.md (proposed path)
- tests/problem_corpus/operation_v1.jsonl (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
