# MAT-ALG-0204 — Exact scalar univariate resultant via Sylvester determinant

Specification v1; drafted, not yet independently reviewed or implementation-ready. Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 87; medium; high correctness risk. Rust native kernel only, no external CAS, no dependency additions. Coordination issue #185; owner assigns execution. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. All proposed signatures below are internal until reviewed; preserve legacy routes.

## Scope and mathematical contract
**Existing:** RationalPolynomial ascending coefficients; ExactMatrix::new and determinant with dimension <=16; no dedicated resultant module in pinned tree. Scope Q[x] two nonzero polynomials degree m,n with m+n<=16. Resultant convention Res(f,g)=a_m^n product_{f(alpha)=0 with mult} g(alpha). If both constants nonzero define resultant 1 (empty determinant); if f constant c, g degree n>0 => c^n; if g constant d, f degree m>0 => d^m. Zero polynomial input returns invalid/unsupported for this API (no inferred degree); separate convention may be reviewed later.

Construct Sylvester matrix S of size m+n with n rows of descending f coefficients shifted right by i=0..n−1 and m rows of descending g coefficients shifted right j=0..m−1. Row layout fixed. Compute det over Q using existing exact matrix determinant; do not use f64 or root formulas. Certificate proposed {input f,g, determinant value, exact elimination trace}. Verifier reconstructs S, checks each row swap, nonzero pivot, row replacement R_j<-R_j−c R_i, optional scaling with determinant correction (simpler forbid scaling), final upper triangular and signed diagonal product. For singular case produce nonzero right nullvector v with S v=0 using exact solve/RREF; verify every component and nonzero. For nonzero result elimination trace certifies determinant. Characteristic-zero polynomial theorem: nonzero degrees, resultant zero iff common root over algebraic closure iff gcd nonunit; not claim real common root. For constants handle separately. Allocate only after checked size, O((m+n)^3) rational operations, cap 16x16, 256 entries, cumulative work/bit limits, no determinant expansion factorial cost. If existing matrix determinant has no trace, generate row operations in this module and cross-check existing determinant in tests; do not duplicate general matrix API.

Keys: Res(x−2,x−3)=−1 (g(2)=−1); reversed +1. Res(x²−2,x−1)=−1 ((sqrt2−1)(−sqrt2−1)=−1); Res(x²−2,x²−3)=1; Res(2x+1,3x+4)=5; Res(x²−2,x²−2)=0; Res(2,x²+1)=4; Res(2,3)=1. Metamorphic Res(g,f)=(-1)^(mn)Res(f,g), Res(cf,g)=c^n Res(f,g). Reject swapped matrix convention, forged pivot, zero claimed without null witness, wrong degree after trailing-zero normalization, huge coefficients and invalid zero polynomial.

## Ownership and integration
- crates/kernel/src/resultant.rs
- crates/kernel/tests/rational_resultant.rs
- crates/kernel/src/lib.rs
Paths not present at baseline are planned. Any change to shared exports must be explicitly within ownership. Use existing exact types, checked operations and a single shared cumulative work budget for nested calls; do not restart allowances per subproblem. Respect stricter existing limits. Check allocations/bit growth before expensive arithmetic; fail closed on exhausted verification or unresolved evidence. No approximate equality, implicit coercion or silently widened guard. Deterministic ordering and serialization where exposed. No public interface changes in this slice unless explicitly stated.

## Acceptance and independent review
The fixtures above are coordinator-derived public keys, not executed engine tests or independent review. Add separately controlled unseen test families, mutations of every certificate field, exact input binding, hard cap tests (including one unit below successful work), unchanged legacy tests and deterministic repeated calls. Verify mathematical certificate, not merely solver equality. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked; exact-head existing seven CI jobs; document actual command results, source paths, scope, limitations, independent reviewer evidence and post-merge SHA. Owner controls assignment and integration. Do not mark complete from CI alone.

## Research references
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope and common evidence rules](../../contracts/task-library-owner-scope.md)
