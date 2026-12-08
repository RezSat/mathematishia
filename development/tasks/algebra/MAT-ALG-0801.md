# MAT-ALG-0801 — Complete bounded bivariate factorization by injective Kronecker encoding

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0211, MAT-ALG-0602. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-001.

## Mathematical contract and implementation algorithm
Admit F(x,y)∈Q[x,y] nonzero with degree in x=d_x, y=d_y; initial d_x,d_y≤2 so encoded degree≤8. For each factor G of F in Q[x,y], deg_x G≤d_x and deg_y G≤d_y by integral domain leading coefficient product. Choose B=d_x+1 (if d_x=0 use ordinary y factorization), encode x=t,y=t^B, exponent e=i+Bj. This is injective on the degree rectangle and true factor images multiply (homomorphism). Extract rational content/leading unit and completely factor univariate H(t)=F(t,t^B) with multiplicities. Every nonconstant multivariate factor has nonconstant image by injectivity; its image up to nonzero scalar is a product of a submultiset of H's irreducibles. Enumerate all nontrivial exponent selections 0..m_i, including powers of t, choose deterministic complement symmetry for splits. Decode each product's coefficients by e divmod B; reject terms outside d_y or beyond degree box. Normalize candidate to chosen monic leading coefficient/order, test exact multivariate division F/G with zero remainder. Recurse on found proper factors (factor image can be reused or refactor), verify full product and multiplicities. If no proper factor and every submultiset examined with complete H factorization, irreducible over Q by injective image argument; if H factorization unresolved or mask cap exceeded, retain unresolved cofactor, no false irreducibility. Candidate image may encode product with carries, exact division is essential. Caps encoded degree8 (later scale only after factor kernel review), factor masks≤4096, terms≤64, exact coefficient budget. Certificate H complete factorization, enumeration outcomes or independent proof for each final factor, exact multivariate reconstruction.

## Derived acceptance keys, adversarial and boundary cases
F=x²−y² encodes t²−t^6 for B3, decoded factors x−y,x+y; xy+1 encodes t^4+1 irreducible over Q implies F irreducible (proper image nonconstant); F=x²+y² encoding t²+t^6 includes monomial t factors, must not infer x factor from t² without division. F=(x+y)^2 multiplicity2. Reject base too small (collision x^B vs y), dropped t factors, incomplete subset enumeration.

## Source and exclusive proposed ownership
MultivariatePolynomial::terms/degree_in, exact ordered division MAT-ALG-0602. Initial complete restricted alternative to broad MAT-ALG-0403; arbitrary bivariate Hensel still open.
- crates/kernel/src/kronecker_factor.rs (proposed path)
- crates/kernel/tests/kronecker_factor_mat_alg_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
