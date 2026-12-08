# MAT-API-2129 — calculus.integrate_exponential_liouville: native Rust, CLI and Python parity

v1 | specification_drafted | interfaces | #185 | high risk | medium | priority 78 | source baseline 2671d5a6ff70659cfa9ead17e87272e358b18090.
Mandatory dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-CAL-0901, MAT-CAL-0601. Family integration: MAT-API-0804 (not a prerequisite for this individual route). Owner assigns one task at a time. Do not implement kernel mathematics here.

## Operation contract
Stable proposed ID: `calculus.integrate_exponential_liouville`. Domain: R.
Request arguments: rational:RationalPoly,exponent:Poly.
Checked result payload: elementary_primitive|proved_non_elementary|unresolved,certificate.
Required kernel capability: MAT-CAL-0901, MAT-CAL-0601. Locate actual integrated API and checked result constructors in pinned source; record exact signatures and paths before admission. If prerequisite unresolved, stop and report, not approximate substitute.

## Independent implementation steps
1. Resolve every argument/result type in the reviewed [operation wire](../../contracts/operation-wire-draft.md); define operation-specific typed enum/struct and strict schema, explicit required/optional fields and domain. Add checked parsing before any kernel allocation, including canonical integer/rational strings, size and dimension checks, unknown/duplicate fields and proof-witness admission. Do not reinterpret an unadmitted domain.
2. Add only this stable ID to the shared reviewed Rust registry. Decode once, invoke the verified kernel operation with one cumulative EvaluationContext, encode its actual checked payload. Preserve original guards, exact/conditional/partial/empty/undefined/unsupported/invalid/resource/verification failure statuses and achieved numerical precision. No mathematical calculation, inference of proof, or fallback solver in transport; untrusted certificate never accepted as verified.
3. Exercise the same request through native Rust typed adapter, shared CLI `mathematishia operation --json` stdin and Python `operation_json` extension. Preserve legacy API/exit/error contracts; if ID already exists verify compatibility rather than duplicate. Proposed files below are optional organization to reconcile with actual shared module before edits.
4. Document only actual admitted scope, exact sample and refusal, and verify installed CLI and wheel. Do not advertise other family members. Family integration MAT-API-0804 checks children later; no need to wait for other kernels.

## Acceptance cases (derived keys, not executed)
Positive mathematical fixture: 2x exp(x²) -> exp(x²); exp(−x²) nonelementary only with theorem gate
Negative and adversarial fixture: resource failure classified nonelementary
For every key instantiate canonical exact request, compare complete semantic response fields across Rust/CLI/Python. Add at least one independent unseen mathematical case from kernel review, wrong domain, malformed/unknown version/field, duplicate key, oversized scalar/shape/output, forged evidence and explicit resource refusal. Verify enclosures contain independently established value with actual width; nonunique witnesses compared mathematically, not prose. For partial results mutate completeness and unresolved components; reject invalid promotion. Exact result no float equality. Record actual commands, exit codes, exact-head CI, independent review and post-merge acceptance; file existence not readiness.

## Owned/proposed paths
- crates/kernel/src/problem_result/operations/calculus_integrate_exponential_liouville.rs (proposed)
- crates/frontend/src/operation/calculus_integrate_exponential_liouville.rs (proposed)
- crates/kernel/src/problem_result/operation_registry.rs (proposed)
- crates/frontend/src/operation.rs (proposed)
- crates/cli/tests/operation_calculus_integrate_exponential_liouville.rs (proposed)
- crates/python/tests/test_operation_calculus_integrate_exponential_liouville.py (proposed)
- crates/cli/PARITY.md (existing)
- crates/python/README.md (existing)
Shared files reconciled by owner; no edits to other operation modules or acceptance policy. Native Rust authority, no runtime external CAS/LLM or unapproved dependency. Review [family scope](./MAT-API-0804.md), [operation catalog](../../contracts/operation-drafts.json) and kernel specs before implementation; original mathematical acceptance mandatory.
