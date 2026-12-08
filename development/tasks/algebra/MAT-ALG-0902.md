# MAT-ALG-0902 — F4-style full Groebner batch scheduler with verified final basis

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0603, MAT-ALG-0901. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-026.

## Mathematical contract and implementation algorithm
Extend ordered Buchberger with batches grouped by minimum lcm total degree, max16 pairs, stable IDs. For each batch call certified Macaulay reduction; verify each original S pair either zero modulo current plus newly accepted rows or produces remainder represented in original ideal. If multiple rows returned, reduce sequentially against growing basis to ensure each new LM genuinely enlarges leading ideal; update representations. Enqueue all pairs with new rows; do not silently drop original queued pairs or rely on rank only. Maintain pair accounting {queued,processed_with_proof,requeued} and basis version; stale pair remains valid as pair of immutable polynomial IDs, if basis reduced during processing requeue or retain original identities. Initial basis immutable until final interreduction. Termination by Dickson plus finite pairs, work cap. Final verification identical to MAT-ALG-0901: all S-pairs and both ideal inclusions independent of batch trace. Compare against simple Buchberger on same bounded corpus, record actual operation counts/time; no speed claim without measurement. Caps basis64, rows/cols prior batch, pairs2048, shared bit/work. No signature F5 criteria; separate expert review.

## Derived acceptance keys and adversarial tests
Same I=<x²−y,xy−1> yields same canonical reduced basis by chosen order; pair batch size1 equals baseline result; permuting generator input order yields same reduced basis but trace may differ. Reject skipped pair with no proof, new row LM reducible by existing basis, stale identity.

## Source and proposed exclusive ownership
MAT-ALG-0404 F4 research and concrete batch/task reuse; final verifier is authoritative.
- crates/kernel/src/f4_scheduler.rs (proposed path)
- crates/kernel/tests/f4_scheduler_mat_alg_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
