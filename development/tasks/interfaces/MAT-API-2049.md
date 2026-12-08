# MAT-API-2049 — transform.fourier_coefficients: native Rust, CLI and Python parity

v1 | specification_drafted | interfaces | #185 | high risk | medium | priority 78 | source baseline 2671d5a6ff70659cfa9ead17e87272e358b18090.
Mandatory dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-TRN-0301, MAT-TRN-0501. Family integration: MAT-API-0610 (not a prerequisite for this individual route). Owner assigns one task at a time. Do not implement kernel mathematics here.

## Operation contract
Stable proposed operation ID: `transform.fourier_coefficients`. Domain: R.
Request arguments: period:pi_multiple,expression:E,variable:S,max_frequency:N.
Checked result payload: a0:ExprResult,cos_coeffs:[ExprResult],sin_coeffs:[ExprResult],normalization.
Required kernel capability: MAT-TRN-0301, MAT-TRN-0501. Before admission, locate actual integrated API and checked result constructors in pinned source; record exact signatures and source paths. If prerequisite unresolved, stop and report, not approximate substitute.

## Independent implementation steps
1. Resolve every argument/result type in the reviewed [operation wire](../../contracts/operation-wire-draft.md); define operation-specific typed enum/struct and strict schema, explicit required/optional fields and domain. Add checked parsing before any kernel allocation, including canonical integer/rational strings, size and dimension checks, unknown/duplicate fields and proof-witness admission. Do not reinterpret an unadmitted domain.
2. Add only this stable ID to the shared reviewed Rust registry. Decode once, invoke the verified kernel operation with one cumulative EvaluationContext, encode its actual checked payload. Preserve original guards, exact/conditional/partial/empty/undefined/unsupported/invalid/resource/verification failure statuses and achieved numerical precision. No mathematical calculation, inference of proof, or fallback solver in transport; untrusted certificate never accepted as verified.
3. Exercise the same request through native Rust typed adapter, existing shared CLI `mathematishia operation --json` stdin command and Python `operation_json` extension. Preserve legacy API/exit/error contracts; if this ID already exists verify compatibility rather than duplicate. Proposed per-operation files below are optional organization to reconcile with actual shared module before edits.
4. Add operation documentation only for actual admitted scope, with exact sample and refusal, and verify installed CLI and wheel. Do not advertise other family members. Family integration MAT-API-0610 independently checks all children later; no need to wait for other kernels to implement this one.

## Acceptance cases (derived keys, not executed)
Positive mathematical fixture: 3+2cos x−sin2x a0=6,a1=2,b2=−1
Negative and adversarial fixture: a0/2 convention lost
For every key instantiate canonical exact request, compare complete semantic response fields across Rust/CLI/Python. Add at least one independent unseen mathematical case from the kernel review, wrong domain, malformed/unknown version/field, duplicate key, oversized scalar/shape/output, forged evidence and explicit resource refusal. Verify enclosures contain independently established value with actual width; nonunique witnesses compared mathematically, not rendered prose. If this operation exposes partial results, mutate completeness and unresolved components and ensure rejected. If exact result, no float equality. Record actual commands, exit codes and exact-head CI, independent review and post-merge acceptance; do not mark ready merely because file exists.

## Owned/proposed paths
- crates/kernel/src/problem_result/operations/transform_fourier_coefficients.rs (proposed)
- crates/frontend/src/operation/transform_fourier_coefficients.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/frontend/src/operation.rs (proposed)
- crates/cli/tests/operation_transform_fourier_coefficients.rs (proposed)
- crates/python/tests/test_operation_transform_fourier_coefficients.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)
Shared files must be reconciled by owner; no edits to other operation modules or acceptance policy. Native Rust authority, no runtime external CAS/LLM, no new dependency without approval. Review [family integration scope](./MAT-API-0610.md), [operation catalog](../../contracts/operation-drafts.json) and kernel specs before implementation; original mathematical acceptance remains mandatory.
