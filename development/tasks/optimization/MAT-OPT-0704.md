# MAT-OPT-0704 — Certified global interval branch-and-bound for polynomial box minima

v1 | specification_drafted | optimization | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0702, MAT-NUM-0501. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For real Q polynomial f on compact rational box dimension<=3, total degree<=6. Maintain queue boxes with certified lower bounds from interval Horner or Bernstein tensor extension (initial use Horner), feasible upper bound from exact evaluation at rational midpoints/corners. Pop box smallest lower, if lower>=incumbent prune (for value optimum only; all minimizers not claimed). Else bisect longest side rational midpoint, children exactly cover parent. Maintain global L=min(lower of remaining boxes, incumbent), U=incumbent; prune certificate tracks covered domain and bound. Stop U−L<=requested ε>0, return value enclosure and feasible point achieving U, not exact optimizer location unless separate proof. If all boxes pruned U exact optimum with witness. Continuity compactness and interval convergence on shrinking boxes ensures theoretical convergence with fair refinement, but budget may stop; report rigorous unmet gap. Cap8192 boxes, depth32, deterministic tie ordering, no constrained non-box or discontinuous functions.

## Derived acceptance keys and adversarial tests
f=(x−1)²+(y+1)² on[-2,2]² true min0 at(1,−1); lower may initially negative from naive interval arithmetic, cannot clamp unless square theorem used. f=x²−x on[0,1] min−1/4. f=−x² on[-1,1] min−1 at endpoints; return one witness not both. Reject omitted box, approximate sample used as lower, false exact minimizer.

## Source and ownership
Certified interval evaluation and polynomial Bernstein range; no replacement for exact rational extrema.
- crates/kernel/src/global_box_min.rs (proposed path)
- crates/kernel/tests/global_box_min_mat_opt_0704.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
