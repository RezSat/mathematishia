# MAT-NUM-0703 — Certified adaptive Taylor quadrature for elementary functions

v1 | specification_drafted | numerics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-CAL-0303, MAT-NUM-0306. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
On each interval J=[m−h,m+h] rational, real f defined and C^(p+1), p even <=6. Obtain interval enclosures of derivatives f^(k)(m) for k<=p via checked symbolic derivatives and interval evaluator; bound M>=sup_J|f^(p+1)| from interval derivative. Taylor integral enclosure Σ_{j=0}^{p/2} f^(2j)(m)*2h^(2j+1)/(2j+1)! ± 2M h^(p+2)/((p+1)!(p+2)). Derive by integrating pointwise Lagrange remainder |t|^(p+1). Verify derivative proof, domain all-defined, each derivative range, coefficient and bound. If derivative unsupported or blows up, fallback range subdivision for continuous admitted function; never use error estimator as proof. Adaptive split cell with largest width; sum enclosures, stop final width<=target or return unmet precision with rigorous enclosure. Max2048 cells,p<=6, repeated derivative expression cap, cumulative budget; improper integrals separate.

## Derived acceptance keys and adversarial tests
f=x² on[0,1],p2 gives m=1/2,h=1/2: 1/4+1/12=1/3, M=0. f=exp x on[-1/2,1/2],p0 approximation1 with M<=2, error<=1/2. f=|x| across0 not C1 so cannot Taylor certify; split or unsupported. Reject missing factorial, wrong remainder exponent and derivative range with pole.

## Source and ownership
MAT-CAL-0303 checked higher derivatives and existing polynomial Simpson task; new elementary certified quadrature.
- crates/kernel/src/taylor_quadrature.rs (proposed path)
- crates/kernel/tests/taylor_quadrature_mat_num_0703.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
