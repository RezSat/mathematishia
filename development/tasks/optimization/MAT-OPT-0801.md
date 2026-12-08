# MAT-OPT-0801 — Certified convex differentiable minimization with strong-convexity stopping

v1 | specification_drafted | optimization | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-MVC-0301, MAT-NUM-0802. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-025.

## Mathematical contract and implementation algorithm
Admit polynomial f on R^n with globally verified Hessian lower μI>0 (initial quadratic or polynomial form sum of convex univariate even powers plus SPD quadratic; certificate termwise Hessian PSD), n≤4. Candidate via gradient descent on certified compact box containing optimum (coercivity from strong convexity: f(x)≥f(0)+g0·x+μ||x||²/2, so minimizer norm≤2||g0||/μ from f(x*)≤f0). Compute Hessian upper norm L over box using interval row sums, step1/L and project to box if needed; candidate generation may be heuristic. Certify global unconstrained optimum error using ||∇f(x)||≤G, then ||x−x*||≤G/μ and gap≤G²/(2μ), exact interval gradients. If boundary projected point gradient nonzero may not meet target, report partial. For constrained box use projected gradient KKT proof separate, not same unconstrained certificate. Iterations≤512, terms≤256, exact/dyadic rounding explicit.

## Derived acceptance keys, adversarial and boundary cases
f=(x−2)^2+(y+1)^2 μ2, optimum(2,−1), gradient0. f=x⁴+x²−2x, f''=12x²+2≥2; at x0 gradient−2 gives distance bound1 and gap≤1, refine. Reject Hessian only sampled, local stationarity for nonconvex.

## Source and exclusive proposed ownership
Convex optimization and certified interval derivative tasks.
- crates/kernel/src/strong_convex_min.rs (proposed path)
- crates/kernel/tests/strong_convex_min_mat_opt_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
