# MAT-ALG-0803 — Sturm isolation over selected real number fields with fiber-root certificates

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0802, MAT-ALG-0201. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-002.

## Mathematical contract and implementation algorithm
For nonzero K[y] where K has chosen real embedding, normalize and square-free decompose. Obtain strict rational Cauchy bound B>1+max|a_i/a_n| by certified enclosures of real field coefficients (refine until finite upper). Sturm signed remainder chain in K[y], evaluate at rational y endpoints and use exact coefficient sign at α. Count distinct roots by variations at nonroot endpoints; midpoint exact root iff K value zero, handle singleton or factor out linear root, maintain counts partition. Represent selected fiber root β by (base field embedding α, K polynomial f, rational isolating bracket or rational singleton, Sturm witness). To compare roots of different K polynomials use gcd in K[y], check common root in interval intersection, otherwise refine to disjoint; sign g(β) via gcd zero test or interval evaluation in both α and β until nonzero enclosure, bounded. For ordered lifting of many polys alternatively isolate square-free product and use gcd/sign each source at each root. Proof Sturm valid over ordered real subfield and finite degree; no assumption β expressed in Q(α). Cap K degree8, y degree8, product degree16 only after approved caps, root count≤32, bisections≤512; resource explicit.

## Derived acceptance keys, adversarial and boundary cases
K=Q(√2), f=y²−α: two real roots ±fourth-root2, positive β∈(1,2). g=y²−α sign0 at β, g=y−1 positive at positive β. f=y²+α has no real roots for positive embedding but two for negative embedding. Reject using abstract field without embedding, false signs, missed root midpoint.

## Source and exclusive proposed ownership
Sturm_count.rs and real_root_isolation.rs rational-only at inspected baseline; no reimplementation for rational K=Q.
- crates/kernel/src/real_field_sturm.rs (proposed path)
- crates/kernel/tests/real_field_sturm_mat_alg_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
