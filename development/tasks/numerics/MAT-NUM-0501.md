# MAT-NUM-0501 — Certified interval elementary expression evaluator

v1 | specification_drafted | numerics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301, MAT-NUM-0303, MAT-NUM-0102. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Typed real expression AST over rational constants, variables with exact boxes, +,−,×,division,int powers,sqrt,exp,log,sin,cos. Bottom-up interval extension, strict source-definedness tri-state AllDefined/SomeUndefinedOrUnproved/NoneDefined only when proven. Division interval containing0 cannot finite-enclose whole image; split variables when budget permits, do not clip. sqrt/log require all-domain nonnegative/positive, exact impossible negative ranges distinguish. exp monotone endpoint enclosures; sin/cos interval use endpoint plus critical points or safe [-1,1], no false tighter bound. Return interval and proof DAG; repeated variables dependency overestimation allowed. Cap4096 nodes,128 splits, exact dyadic output precision, cumulative. No general interval solving.

## Coordinator-derived public acceptance keys
x−x on [0,1] encloses[-1,1] unless exact simplification proof0; 1/x on[-1,1] unresolved/partial domain; sqrt([-2,-1]) none defined; exp[0,0]=1. Reject clipping negative domain and falsely exact enclosure.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/interval_expr.rs (proposed path)
- crates/kernel/tests/interval_expr_mat_num_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
