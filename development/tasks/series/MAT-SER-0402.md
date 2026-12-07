# MAT-SER-0402 — Hypergeometric Gosper and creative-telescoping design

v1 | research_required | series | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0401, MAT-ALG-0205. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For t(k+1)/t(k)=r(k), Gosper solve r(k)R(k+1)−R(k)=1. Review shift-free normal form a/b*c(k+1)/c(k), dispersion via resultant and integer roots, derive polynomial equation a(k)X(k+1)−b(k−1)X(k)=c(k), degree bound including leading cancellation. Verify any found rational R and exceptional zeros/factorial domains; failure only proven if theorem bound and all cases established. For parameter n, creative telescoping certificate Σ p_i(n)t(n+i,k)=Δ_k G, finite support and boundary terms, recurrence with nonzero leading coefficient. Deliver bounded separate normal form, ansatz and verification tasks.

## Independently derived public keys and adversarial cases
t=1/(k(k+1)) telescopes; Σ binomial(n,k)=2^n via Pascal recurrence and endpoints; reject ratio undefined at support endpoints and proof missing initial values.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- development/architecture/MAT-SER-0402.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
