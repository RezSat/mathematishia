# MAT-ALG-1102 — Finite quotient radical detection by trace form

v1 | specification_drafted | algebra | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0213, MAT-ALG-0901, MAT-LIN-0301. Owner assigns execution. Extended scope X-066.

## Mathematical contract and implementation algorithm
Given verified finite-dimensional commutative Q-algebra A=Q[x]/I with basis B and multiplication matrices M_xi, construct M_b for each basis monomial by checked matrix powers/products. Form T_ij=Tr(M_bi M_bj) exactly. In characteristic zero, kernel of trace bilinear form equals nilradical: over algebraic closure finite Artin algebra decomposes into local algebras, multiplication trace is local dimension times residue, nilpotent part zero, positive integer weights nonzero; pairing on residue fields nondegenerate. Independent theorem review. Compute exact rank/kernel. I radical iff T nonsingular (zero algebra special). For each kernel vector v convert to polynomial h, verify nilpotence M_h^d=0 with d=dim A; add these h to original ideal and recompute verified Groebner basis; resulting ideal is radical by quotient trace theorem and basis of kernel. Verify radical quotient dimension rank(T). d≤16,n≤4, d² trace operations and shared matrix budget; no positive-dimensional radical claim.

## Derived acceptance keys and adversarial cases
I=<x²> B=(1,x), T=diag(2,0), radical<x>; I=<x²−1> T=diag(2,2) radical. I=<x²,y²> rank1 radical<x,y>. Reject trace matrix from unverified quotient or rank via tolerance.

## Public operation
polynomial.zero_dimensional_radical (Q): generators:[MVPoly],variables:[S] -> radical_basis,trace_rank,nilpotence_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/quotient_trace.rs (proposed)
- crates/kernel/tests/quotient_trace_alg_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
