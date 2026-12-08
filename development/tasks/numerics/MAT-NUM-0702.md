# MAT-NUM-0702 — Certified polynomial interval range by Bernstein coefficients

v1 | specification_drafted | numerics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For rational polynomial p on rational [a,b], a<=b, substitute x=a+(b−a)t, t∈[0,1], coefficients c_k in power basis degree n<=16. Convert b_i=Σ_{k=0}^i c_k C(i,k)/C(n,k). Identity t^k=Σ_{i=k}^n C(i,k)/C(n,k)*C(n,i)t^i(1−t)^(n−i); basis nonnegative sum1, hence p∈[min b_i,max b_i]. For a=b evaluate exactly. De Casteljau midpoint subdivision: triangular averages of coefficients, left edge gives left child, reversed right edge right child; verify each child's coefficients from original affine substitution independently. Adaptive split widest bound contribution, maintain exact partition, use union min/max; target global range width is not generally achievable when function varies (request tightness relative to sample extrema or cell width, distinguish). Degree<=16, cells<=4096, bit caps. For sign proof if all coefficients >0 strictly positive; zero coefficients require nonnegative only, no claim of absence of zeros. Useful for CAD visual signs and quadrature; do not replace existing Horner range unless tighter certificate validated.

## Derived acceptance keys and adversarial tests
p=t²−t on[0,1]: b=(0,−1/2,0) range[-1/2,0], after midpoint halves both range[-1/4,0], true min−1/4. p=1−t² b=(1,1,0) nonnegative not strictly positive. p constant3 exact. Reject using min sampled values as lower enclosure and false strict sign when zero possible.

## Source and ownership
RationalPolynomial::coefficients/evaluate and existing interval draft; binomial coefficient kernel if integrated.
- crates/kernel/src/bernstein_range.rs (proposed path)
- crates/kernel/tests/bernstein_range_mat_num_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
