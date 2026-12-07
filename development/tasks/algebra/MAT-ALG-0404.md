# MAT-ALG-0404 — Bounded exact linear algebra F4-style batch reduction research

v1 | research_required | algebra | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0303, MAT-ALG-0207. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Choose batch of S-pairs by degree, symbolic preprocessing collects required monomial multiples of existing basis, sparse Macaulay matrix rows with fixed term order, exact row elimination and extract reduced rows with new leading terms. Track row operations as generator representations; independently verify final Buchberger S-pairs and ideal equality, not rely on matrix heuristic. Resolve row/column caps, criteria for discarding pairs, deterministic ordering, rational coefficient swell, and F5 signatures as separate future research. Deliver reviewed algorithm and comparisons vs current Buchberger using same accepted inputs; no speed claim without measurement.

## Independently derived public keys and adversarial cases
I=<x²−y,xy−1> gives S-pair x? reduction generates y²−x (since y(x²−y)−x(xy−1)=x−y²); verify generator representation. Reject dropped pair without theorem, mismatched monomial order.

## Source and ownership
groebner.rs verified bounded Buchberger; reuse certificates.
- development/architecture/MAT-ALG-0404.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
