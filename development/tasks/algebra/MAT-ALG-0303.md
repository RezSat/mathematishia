# MAT-ALG-0303 — Term-order representation and FGLM conversion design

v1 | research_required | algebra | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0213. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Design explicit ring/order context lex, graded lex, graded reverse lex; define exponent comparison and prove multiplicative well-order. No silent order change. FGLM for finite quotient dimension d<=16: enumerate target monomials in increasing order, compute residue vector via old multiplication matrices; exact dependence against accepted columns -> relation m−Σ c_i b_i; prune multiples of new leading monomials; independent vector adds standard basis. Stop when border exhausted, not merely d columns. Require proof frontier finite, generated ideal equality both directions, target S-pair and reducedness certificates. F4/F5 are separate research, not implement here. Resolve source multivariate fixed lex changes and compatibility.

## Independently derived public acceptance keys
I=<x²−y,y²−1> dimension4, verify old/new ideals via bidirectional reductions; I=<x²,y²> nonradical same dimension; positive-dimensional I=<xy> refuse; term order must distinguish x² and xy² for lex vs degree order.

## Source and ownership
groebner.rs and multivariate_polynomial.rs fixed lex; reuse MAT-ALG-0213.
- development/architecture/MAT-ALG-0303.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
