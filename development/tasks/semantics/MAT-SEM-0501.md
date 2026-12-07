# MAT-SEM-0501 — Capture-avoiding substitution and scoped expression validation

v1 | specification_drafted | semantics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
After scoped representation review, implement validated finite AST with free Symbol and bound index 0=nearest binder, Lambda body depth+arity, Sum bounds evaluated outside index binder and body depth+1. Validate each bound index<depth. Define shift(d,cutoff): increase indices≥cutoff, recurse binder with cutoff+arity. Free-symbol substitution traverses, shifts replacement by depth before inserting; beta application substitutes index0 with lifted argument, then decrements surviving outer references. For multiple parameters use simultaneous substitution/explicit nested lambdas per contract. Piecewise branch guards ordered; evaluate only first true branch, undefined earlier guard propagates. Preserve source conditions and distinguish unbound variable. Bound depth128,nodes4096,branches32,substitution growth checked before duplication. Verify alpha-equivalence via same canonical bound-index structure, no recursion.

## Coordinator-derived public acceptance keys
λx.y with y↦x retains free x; (λx.λy.x)(y) returns λz.y, not λy.y; sum index shadows outer symbol; invalid dangling index rejected; piecewise x=0→0 otherwise1/x at0 defined. Reject unchecked shifting/overflow.

## Source and exclusive proposed ownership
mathema/src/expr.rs and definedness.rs; new representation after MAT-SEM-0301.
- crates/mathema/src/scoped_expr.rs (proposed path)
- crates/mathema/src/lib.rs (existing path at pinned tree)
- crates/mathema/tests/scoped_expr.rs (proposed path)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-045: [capture-avoiding substitution and guard composition](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
