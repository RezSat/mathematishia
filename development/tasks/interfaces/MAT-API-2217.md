# MAT-API-2217 — special.hypergeometric_euler_real: native Rust, CLI and Python parity

v1 | specification_drafted | interfaces | #185 | high risk | medium | priority 78 | source baseline 2671d5a6ff70659cfa9ead17e87272e358b18090.
Mandatory dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-TRN-1102. Family integration: MAT-API-1103 (not a prerequisite for this route). Owner assigns one task at a time. Do not implement kernel mathematics here.

## Operation contract
Stable proposed ID: `special.hypergeometric_euler_real`. Domain: R.
Request arguments: a:Q,b:Q,c:Q,argument:Q,width:Q.
Checked result payload: enclosure,normalization_and_tail_certificate.
Required kernel capability: MAT-TRN-1102. Locate actual integrated API and checked result constructors in pinned source; record exact signatures and paths before admission. If prerequisite unresolved, stop and report, not approximate substitute.

## Independent implementation steps
1. Resolve every argument/result type in the reviewed [operation wire](../../contracts/operation-wire-draft.md); define operation-specific typed enum/struct and strict schema, explicit required/optional fields and domain. Add checked parsing before allocation: canonical integer/rational strings, size and dimension checks, unknown/duplicate fields and proof-witness admission. Do not reinterpret unadmitted domains.
2. Add only this stable ID to the reviewed Rust registry. Decode once, invoke verified kernel with one cumulative EvaluationContext, encode actual checked payload. Preserve original guards, exact/conditional/partial/empty/undefined/unsupported/invalid/resource/verification failure statuses and achieved precision. No mathematical calculation, proof inference or fallback solver in transport; revalidate untrusted evidence.
3. Exercise identical request via Rust typed adapter, shared CLI `mathematishia operation --json` stdin and Python `operation_json`. Preserve legacy API/exit/error contracts; if ID exists verify compatibility rather than duplicate. Proposed paths are optional organization to reconcile before edits.
4. Document actual scope, exact sample and refusal; test installed CLI and wheel. Do not advertise other family members. Family integration MAT-API-1103 checks children later; no need to wait for other kernels.

## Acceptance cases (derived keys, not executed)
Positive mathematical fixture: 2F1(1,1;2;z)=−ln(1−z)/z for z≠0,z<1, value1 at0; z=−1 gives ln2. a0 ->1. Reject c≤b, z≥1, using normalized F missing Γ(c).
Negative and adversarial fixture: Negative fixtures in kernel specification; malformed schema, wrong domain, forged certificate, resource cap
Instantiate canonical exact request for each key and compare complete semantic payload across Rust/CLI/Python. Add independent unseen case from kernel review, wrong domain, malformed/unknown version/field, duplicate key, oversized scalar/shape/output, forged evidence and resource refusal. Verify enclosure inclusion and actual width, nonunique witnesses mathematically not prose; mutate partial/complete claims. No float equality for exact. Record actual commands, exit codes, exact-head CI, independent review and post-merge evidence; file existence not readiness.

## Owned/proposed paths
- crates/kernel/src/problem_result/operations/special_hypergeometric_euler_real.rs (proposed)
- crates/frontend/src/operation/special_hypergeometric_euler_real.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/frontend/src/operation.rs (proposed)
- crates/cli/tests/operation_special_hypergeometric_euler_real.rs (proposed)
- crates/python/tests/test_operation_special_hypergeometric_euler_real.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)
Shared files reconciled by owner; no edits to other route modules or acceptance policy. Native Rust authority, no runtime external CAS/LLM or unapproved dependency. Review [family scope](./MAT-API-1103.md), [catalog](../../contracts/operation-drafts.json) and kernel specs; original mathematical acceptance mandatory.
