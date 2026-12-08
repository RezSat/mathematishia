# MAT-IO-1201 — Strict mathematical token-box candidate parser without OCR guessing

v1 | specification_drafted | input_output | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-IO-0304, MAT-IO-0301, MAT-SEM-0501. Owner assigns execution. Extended scope X-126.

## Mathematical contract and implementation algorithm
Accept external OCR/token input as bounded list {text alternatives, integer bbox, optional confidence metadata}, page dimensions, never image content or model proof. Validate boxes in bounds, nonempty/ordered spans, token whitelist, max256 tokens/4 alternatives each. Build deterministic small candidate grammar: horizontal row, fraction bar with numerator above/denominator below overlapping x, superscript if baseline relation and horizontal adjacency, parentheses; geometric ambiguity yields multiple ASTs, not chosen by confidence alone. Use bounded chart parser or candidate enumeration cap64, each AST lowered through existing source-aware grammar; provenance maps every AST token to source box IDs, no missing tokens except explicit whitespace. If one admitted candidate return normalized request with ambiguity status; >1 require caller choice, none unsupported. Confidence only ranking not correctness. No OCR engine, file/network access, arbitrary text eval.

## Derived acceptance keys and adversarial cases
x followed by high-right 2 candidates x² vs x*2 if uncertain, expose both; stacked 1/bar/2 ->1/2; ambiguous minus vs fraction, require choice. Reject out-of-page box, malformed alternatives, silently dropping symbol.

## Public operation
notation.token_box_candidates (structured): page:{width:N,height:N},tokens:[TokenBox],domain:S -> candidate_requests,span_provenance,ambiguity_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/frontend/src/token_box_adapter.rs (proposed)
- crates/frontend/tests/token_box_adapter_io_1201.rs (proposed)
- crates/frontend/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-045: [capture-avoiding substitution and guard composition](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
