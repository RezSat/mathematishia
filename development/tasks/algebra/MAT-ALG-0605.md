# MAT-ALG-0605 — Primitive element recovery for selected real quadratic embeddings

v1 | specification_drafted | algebra | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0402, MAT-ALG-0301, MAT-ALG-0205. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Admit two certified real algebraic roots α,β of irreducible Q polynomials f,g with deg product<=8 (quadratic first). For c∈{1,2,...,8}, compute θ=α+cβ by selected-root arithmetic and canonical minpoly h. K=Q[T]/h, embedding T→θ. Form f(X), c^deg(g)g((T−X)/c) in K[X]; monic gcd by field EGCD. If gcd linear X−A(T), set B=(T−A)/c. Verify f(A)=g(B)=0 in K and A+cB=T. Ensure selected embeddings match α,β: evaluate A(θ),B(θ) exactly using MAT-ALG-0402 and compare selected real roots, not approximate sign only. If degree gcd>1 or wrong embedding, try next c; budget exhaustion explicit. Nonzero homomorphism from Q(α), Q(β) injective because source minpolys irreducible; equality θ∈Q(α,β) and recovered α,β∈K prove combined field. Degree cap8, attempts8, K coefficient and polynomial degree caps, no theorem that finite c cap always succeeds. Output {h,θ, mapsA,B, gcd_cert} not arbitrary complex embeddings.

## Acceptance fixtures and failure tests

α=√2,β=√3,c=1 gives θ minpoly t⁴−10t²+1; α=(θ³−9θ)/2, β=(11θ−θ³)/2; check θ³=11√2+9√3? actual (√2+√3)^3=11√2+9√3, yes. α=β=√2 -> θ=2√2, degree2, maps T/2 each. α=−β, c1 θ0 may gcd degree2; c2 separates. Reject wrong conjugate or reducible h.

## Source and ownership

algebraic_extension.rs bounded abstract fields, polynomial_residue.rs and existing selected-root drafts; field polynomial division generalization prerequisite review.
- crates/kernel/src/primitive_embedding.rs (proposed path)
- crates/kernel/tests/primitive_embedding_mat_alg_0605.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
