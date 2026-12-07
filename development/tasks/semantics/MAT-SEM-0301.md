# MAT-SEM-0301 — Lexically scoped binders and finite function definitions

v1 | research_required | semantics | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Define typed binder Sum(index,lo,hi,body), Lambda(formals,body) and finite ordered Piecewise(branch guards,values,default optional), not general recursion. Decide de Bruijn indices or alpha-normalized fresh IDs; recommend indices with explicit free Symbol. Bounds evaluated outside sum binder, body under depth+1. Shift free index references on insertion, substitute only free symbols, lift replacement across depth. Function application simultaneous capture-avoiding substitution, reject arity and recursive cycles. Piecewise evaluates only selected branch; earlier false guards required, undefined guard distinct from false; no default means undefined if none selected. Deliver representation and lowering design, guard semantics, alpha-equivalence and versioning; prove substitution lemma by constructor induction. Bound depth128/nodes4096/branches32; no global equivalence.

## Independently derived public acceptance keys
Substitute y↦x into λx.y must leave x free (not λx.x); λx.x alpha-equivalent to λz.z; sum x from1 to3 of x=6, outer x unchanged; piecewise x=0→0, otherwise 1/x defined at 0; no default at x<0 undefined. Reject cyclic definition and wrong arity.

## Source and ownership
Existing mathema/src/expr.rs and definedness.rs are normalized scalar expressions, not evidence of scoped binders.
- development/architecture/MAT-SEM-0301.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-045: [capture-avoiding substitution and guard composition](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
