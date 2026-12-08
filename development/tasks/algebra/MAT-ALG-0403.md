# MAT-ALG-0403 — General multivariate factorization strategy and certificate boundary

v1 | research_required | algebra | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0211, MAT-ALG-0303. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Resolve bounded Q[x,y] factorization: primitive content wrt y, square-free decomposition, choose good rational evaluation x=a preserving y degree and square-free factors; use multivariate Hensel lifting in x−a and degree/coefficient bounds, recombination by exact division. Specify exceptional specialization (factor degree drops, coalescence, extraneous splitting), prove completeness of exhaustive recombination before claiming irreducible; compare Kronecker substitution candidate recovery with degree bounds and exact division, never use irreducible univariate image as unconditional proof unless degree conditions established. Deliver bounded bivariate design degree≤6, explicit certificate and split tasks for content, evaluation, lifting and recombination.

## Independently derived public keys and adversarial cases
(x+y)(x−y)=x²−y²; specialization x=0 yields repeated −y² and is bad; xy+1 irreducible in Q[x,y] via primitive linear y; specialization x=0 constant loses degree. Reject failure-to-find proof.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- development/architecture/MAT-ALG-0403.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
