# MAT-MUL-1002 — Polynomial conservative fields and certified line integrals

v1 | specification_drafted | multivariate | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201. Owner manages implementation. Extended scope X-060.

## Mathematical contract and implementation algorithm
Polynomial F on entire R^n,n≤3. Check ∂jFi=∂iFj coefficient-wise. Construct φ by termwise integrate F1 in x1 constant0, for i≥2 integrate Fi−∂iφ in xi; verify residual independent of earlier coordinates. Verify ∇φ=F and φ(0)=0. Piecewise C1 path endpoints integral φ(b)−φ(a) by chain rule. If curl fails return nonzero difference polynomial, find rational witness on (d+1)^n grid under cap. Optional polynomial parametric path substitute and integrate dot product directly, crosscheck. No inference for rational fields with holes. Degree12,term512,work cap.

## Derived acceptance keys and adversarial tests
F=(2xy,x²) φ=x²y, from(0,0) to(1,2) integral2; F=(-y,x) not conservative. Reject punctured-plane curl-free generalization.

## Proposed public route
vector_field.polynomial_potential (Q): field:[MVPoly],start:Vec optional,end:Vec optional,path:[Poly] optional -> potential_or_counterexample,line_integral optional,gradient_certificate. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/conservative_polynomial.rs (proposed)
- crates/kernel/tests/conservative_polynomial_mul_1002.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
