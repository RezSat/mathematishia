# MAT-IO-1001 — Secure bounded Content MathML round-trip and refusal contract

v1 | specification_drafted | input_output | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-IO-0301, MAT-IO-0303, MAT-SEM-0201. Owner manages implementation. Extended scope X-064.

## Mathematical contract and implementation algorithm
Whitelist Content MathML math,apply,ci,cn integer/rational,plus,times,minus,divide,power,eq,lt,leq,gt,geq and reviewed elementary function tags. Disable DTD/entity expansion/external resources and file/network access; namespace exact MathML, preflight bytes32768,depth128,nodes4096. Reject presentation ambiguity, unsupported binder, unknown tags, mixed content, malformed rational separator, zero denominator. Lower to shared source-aware AST preserving operand order and guards. Deterministic escaped XML renderer; parse(render(expr)) equivalent normalized semantics and guards, no fabricated original spans. No unapproved XML dependency.

## Derived acceptance keys and adversarial tests
apply divide ci x ci x preserves x≠0; integer2 + rational1/3 ->7/3. Reject csymbol, DTD/entity, mfrac heuristic, oversized tree.

## Proposed public route
notation.mathml_content (structured): mode:parse|render,input:S,domain:S -> expression_or_xml,guards,diagnostics. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/frontend/src/mathml_content.rs (proposed)
- crates/frontend/tests/mathml_content_io_1001.rs (proposed)
- crates/frontend/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
