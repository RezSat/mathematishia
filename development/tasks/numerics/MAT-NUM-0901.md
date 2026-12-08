# MAT-NUM-0901 — Forward automatic differentiation with checked dual numbers

v1 | specification_drafted | numerics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-MVC-0301. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-038.

## Mathematical contract and implementation algorithm
Typed dual value (v,d vector) with v,d either exact Q for polynomial slice or certified intervals for elementary; seed selected variable derivative unit, constants0. For add/sub componentwise, product (uv,u'v+uv'), reciprocal (1/u,−u'/u²) only source u nonzero, integer power by chain with guard, elementary exp/log/sin/cos/sqrt derivative rules with definedness/differentiability (sqrt derivative needs positive input; at0 derivative may undefined despite value defined). Traverse expression DAG topologically once, memoization per source ID/context, derivative intervals outward. Verify each local rule and original source guards, compare exact polynomial gradients independently. For Hessian use second-order jets storing symmetric H, product H= vH_u+uH_v+grad_u grad_v^T+grad_v grad_u^T; unary H=φ'' grad grad^T+φ' H. Initial gradient first, Hessian only polynomial or reviewed φ''; caps variables≤8,nodes4096, derivative entries≤64, cumulative. No finite difference as exact AD.

## Derived acceptance keys and adversarial tests
f=x²y at(2,3) value12, grad(12,4), Hessian[[6,4],[4,0]]. f=sin(x²) at0 derivative0; sqrt x at0 value0 but derivative unsupported/undefined. Reject division guard lost, wrong seed order, forged local derivative.

## Source and proposed exclusive ownership
Existing symbolic differentiation and multivariate polynomial source; AD numerical DAG complementary.
- crates/kernel/src/dual_ad.rs (proposed path)
- crates/kernel/tests/dual_ad_mat_num_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
