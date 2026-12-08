# MAT-SEM-0502 — Exact finite function application and integer bounded sums

v1 | specification_drafted | semantics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0501, MAT-SER-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For finite nonrecursive typed definitions f(u1..un)=body, validate acyclic dependency graph, arity, no free local indexes; evaluate strict arguments except declared piecewise semantics, apply capture-avoiding substitution, preserve conditions. Sum with exact integer endpoints lo,hi, evaluate inclusive count hi−lo+1 before allocation, empty0; optimize polynomial body with discrete antidifference only if checked free variables and exact polynomial conversion. Otherwise exact bounded enumeration, no unevaluated terms replaced zero. Cap64 definitions,8 args,4096 sum terms, depth128 cumulative; recursion forbidden. Certificate call binding and term/antidifference proof.

## Coordinator-derived public acceptance keys
f(x)=x²+1,f(2)=5; sum k=1..3 k²=14; sum 3..1=0; f(g(x)) retains g source guard, recursive f rejected. Wrong arity/guard missing reject.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/scoped_eval.rs (proposed path)
- crates/kernel/tests/scoped_eval_mat_sem_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-045: [capture-avoiding substitution and guard composition](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
