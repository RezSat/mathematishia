# MAT-IO-0401 — Verified operation-level parser ambiguity and fuzz acceptance

v1 | specification_drafted | input_output | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-IO-0301, MAT-IO-0302. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Build deterministic grammar corpus of supported precedence, implicit adjacency, Unicode equivalence and malformed inputs; generate typed AST then canonical render/parse and verify semantic AST/domain equivalence. For intentionally ambiguous syntax require diagnostic alternatives or documented disambiguation, never silent meaning change. Fuzz bounded token mutations, nesting/long literal caps, invalid Unicode spans, no executable commands; each seed reproducible, resource outcomes distinct. Test legacy parser unchanged. Max10000 cases/run, cap tokens/bytes; no claim all natural language supported.

## Independently derived public keys and adversarial cases
−x² vs (−x)², 1/2x declared left association, π vs pi token policy; invalid \input command, malformed matrix, UTF-8 offsets. Reject accepted injection or silent altered source guard.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/parser_acceptance.rs (proposed path)
- crates/kernel/tests/parser_acceptance_mat_io_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
