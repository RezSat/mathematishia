# MAT-STA-0704 — Logistic regression with certified finite objective and gradient checks

v1 | specification_drafted | statistics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301, MAT-NUM-0501, MAT-OPT-0704. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Binary y∈{0,1}, rational design X n<=128,p<=4, explicit L2 penalty λ>0 applied to all coefficients (including intercept if present) to ensure strict convexity. Negative log likelihood F(β)=Σ[softplus(z_i)−y_i z_i]+λ||β||²/2, z_i=X_iβ. Stable softplus max(0,z)+log(1+exp(-|z|)); sigmoid for z>=0 1/(1+exp(-z)), z<0 exp(z)/(1+exp(z)). Gradient X^T(σ−y)+λβ, Hessian X^T diag(σ(1−σ))X+λI PSD+λI, strong convexity. Bound optimum norm≤sqrt(2n ln2/λ) since F(0)=n ln2 and loss nonnegative; choose rational B conservative for box. Compute approximate candidate via gradient descent with step1/L, L=λ+(1/4)Σ||X_i||², using certified interval gradients rounded to midpoint. Acceptance: independently evaluate gradient enclosure norm bound G, ||β−β*||₂≤G/λ and objective gap≤G²/(2λ); derive from strong convexity. Stop certified target or partial candidate with rigorous bounds. Cap iterations512, exp/log range resources. No unpenalized separation/causal inference or significance claims.

## Derived acceptance keys and adversarial tests
Intercept-only balanced y=(0,1), X=1, λ1 ->β0 exact by symmetry. All y1 with λ>0 unique positive finite optimum, cannot claim exact rational. At β0 gradient for one y1=−1/2. Extreme z=1000 stable softplus or resource, not overflow or NaN. Reject λ0 in this slice, labels other than0/1, fabricated convergence.

## Source and ownership
Proposed statistics module; certified scalar functions and strong convexity proof.
- crates/kernel/src/logistic_regression.rs (proposed path)
- crates/kernel/tests/logistic_regression_mat_sta_0704.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
