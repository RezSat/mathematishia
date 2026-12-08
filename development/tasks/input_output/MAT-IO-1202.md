# MAT-IO-1202 — Verified straight-line mathematical evaluation IR and safe code export

v1 | specification_drafted | input_output | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-1202, MAT-NUM-0901, MAT-IO-0303. Owner assigns execution. Extended scope X-127.

## Mathematical contract and implementation algorithm
Lower admitted source-bound polynomial/rational/elementary expression DAG to typed SSA-like straight-line instructions Constant(Q),Input(index),Add,Mul,Inv,integer Pow,reviewed elementary calls. Topological order, explicit guard checks before partial ops; common subexpression elimination only identical domain-aware nodes, preserve source guards. Verify each instruction corresponds to source DAG and symbolic equivalence of final expression; evaluator calls checked Rust context exact/interval operations. Export deterministic Rust or Python expression/code text only from whitelist, sanitize/mangle identifiers, no execution of arbitrary user code, no dependency imports beyond documented safe standard types; generated approximate code must label numeric semantics and guard handling, exact rational exports use Fraction or documented Rust types. Test generated text via separate sandboxed fixture, not user-provided eval; no JIT. Cap instructions4096,inputs32,output bytes2MiB.

## Derived acceptance keys and adversarial cases
(x+1)^2+(x+1) shares x+1, result5 at x1? (2)^2+2=6; verify6. x/x guard x≠0 preserved despite CSE. Reject identifier code injection and generated f64 labeled exact.

## Public operation
expression.export_ir (structured): source:E,variables:[S],target:ir|rust|python,domain:S -> typed_ir_or_code,guard_and_equivalence_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/frontend/src/evaluation_ir.rs (proposed)
- crates/frontend/tests/evaluation_ir_io_1202.rs (proposed)
- crates/frontend/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
