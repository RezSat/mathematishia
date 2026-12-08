# MAT-ALG-0802 — Polynomial arithmetic over a certified selected real number field

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0402, MAT-ALG-0301. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-002.

## Mathematical contract and implementation algorithm
Field K=Q(α) with irreducible monic h degree≤8 and selected real embedding α. K elements reduced Q[T] mod h; zero iff all coefficients0, sign via exact sign of representative at α (MAT-ALG-0203). New K[y] dense polynomial with immutable field context. Addition/multiplication coefficient-wise, derivative characteristic0, Euclidean divrem using field inverse of leading coefficient, monic gcd/extended gcd, square-free decomposition by derivative. Verify all divisions, Bezout identities, degrees, pairwise coprime factors and multiplicities; no coercion between distinct α embeddings or noncanonical field context without checked map. For real-root isolation next task requires signs of K coefficients and K rational evaluations, this task supplies them. Degree y≤8, K degree≤8, total coefficient terms≤128, exact bit/work caps, no arbitrary extension tower flattening here. Proposed API FieldPolynomial::new(field,coeffs), divrem, gcd, eval_rational, sign_at_rational, verify_divrem.

## Derived acceptance keys, adversarial and boundary cases
α=√2>0, f=y²−α²=y²−2 in K; g=y−α divides f, quotient y+α. gcd(y²−2,y−α)=y−α; evaluating y=1 gives f=−1. sign(α−3/2)<0 and negative embedding differs. Reject reducible h or cross-context operation, nonunit inverse.

## Source and exclusive proposed ownership
Existing algebraic_extension.rs and polynomial_residue.rs, reuse field operations; general K[y] proposed.
- crates/kernel/src/real_field_polynomial.rs (proposed path)
- crates/kernel/tests/real_field_polynomial_mat_alg_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
