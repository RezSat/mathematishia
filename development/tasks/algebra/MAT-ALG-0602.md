# MAT-ALG-0602 — Explicit monomial order contexts and ordered polynomial normal forms

v1 | specification_drafted | algebra | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0303. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Do not mutate legacy MultivariatePolynomial sorted-name lex semantics. Introduce OrderedRing {ordered_variables: unique Symbol[], coefficient_domain:Q, order:Lex|GrLex|GrevLex}. Exponent vectors length n, nonnegative checked u32. Compare lex first differing exponent; grlex compare total degree then lex; grevlex compare degree then at LAST differing position smaller exponent means larger monomial. Use checked sums, stable serialization of explicit variable order; different ring IDs incompatible absent checked reindexing.
For each comparator prove total order, translation invariance (adding same exponent vector preserves comparison), well-order: degree orders finite monomials per degree, lex on N^n well-order by induction. Store terms canonical nonzero coefficients, descending by comparator; do not use BTreeMap<Vec<u32>> default ordering as the leading term for nonlex. Convert from existing polynomial via explicit variable map; verify evaluation and exponent correspondence.
Ordered multivariate division input f and ordered divisors g_i!=0 in same ring. While p!=0: LT(p)=c m, find first i LM(g_i)|m, q=c/lc(g_i)*m/LM(g_i); update p-=q g_i, Q_i+=q; else move LT(p) to remainder, p-=LT(p). Leading monomial strictly decreases (verify after each iteration). Check f=ΣQ_i g_i+r, every r monomial indivisible by all LM(g_i), quotient term/step witnesses. Normal form unique only for verified Groebner basis, not arbitrary divisors. n<=8, degree<=32, terms<=1024, steps<=4096; stop before overflow; cap violations distinct.

## Acceptance fixtures and failure tests

For x>y>z, x²>xy² lex; xy²>x² both degree orders. xz vs y² (degree2): lex xz>y², grevlex y²>xz. For f=x²+y and g=x+y in lex x>y, quotient x−y, remainder y²+y. Division by zero invalid, incompatible ring invalid, reordered variables must explicitly map, deg overflow refused. Metamorphic comparator translation, transitivity, permutation roundtrip and exact recomposition. Reject forged LT determined by legacy key order.

## Source and ownership

Read actual MultivariatePolynomial::try_new, variables, terms, coefficient, multiply, substitute in multivariate_polynomial.rs; multivariate_division.rs legacy route retained. MAT-ALG-0502 depends conceptually on this task; add dependency in registry separately.
- crates/kernel/src/ordered_polynomial.rs (proposed path)
- crates/kernel/tests/ordered_polynomial_mat_alg_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
