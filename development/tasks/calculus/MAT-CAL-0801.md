# MAT-CAL-0801 — Multivariate rational identity and domain-preserving cancellation

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0602, MAT-ALG-0801, MAT-SEM-0302. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-005.

## Mathematical contract and implementation algorithm
Represent R=N/D∈Q[x_1,..,x_n] with D!=0 and original source guards all nonzero denominators, explicit variables/order. For equality on common domain compare N1D2−N2D1 coefficient-wise zero; domain equality not inferred. For bounded bivariate case use complete factorization to cancel common factors min exponents, normalize denominator leading unit, verify cross product N D' = N' D and source guard implication target denominator nonzero (because D=D'G). For multivariate gcd unavailable, admit supplied common divisor G with exact divisions, no claim fully reduced. Arithmetic addition/multiplication/division compose source guards plus divisor numerator nonzero; derivative quotient rule with explicit selected variable. To prove domain inclusion only use factor-divisibility or reviewed CAD for bivariate real constraints; otherwise conditional unknown. n≤4, initial complete bivariate factor cap, terms≤256, degree≤16. No cancellation of original holes or arbitrary simplification equivalence.

## Derived acceptance keys, adversarial and boundary cases
(x²−y²)/(x−y) ->x+y on x≠y, not global; (x y)/(x) ->y guard x≠0; derivative x/(x+y) wrt x=y/(x+y)², source guard. Zero numerator still D≠0. Reject equality based on samples, lost parameter restriction.

## Source and exclusive proposed ownership
rational_function.rs univariate, multivariate polynomial existing; new representation separate.
- crates/kernel/src/multivariate_rational.rs (proposed path)
- crates/kernel/tests/multivariate_rational_mat_cal_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-002: [definedness-preserving rewriting](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
