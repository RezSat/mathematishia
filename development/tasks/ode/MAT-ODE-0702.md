# MAT-ODE-0702 — Certified Taylor jets and global error propagation for polynomial systems

v1 | specification_drafted | ode | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0701, MAT-SER-0302, MAT-NUM-0501. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For y'=F(t,y) polynomial vector, degree<=4, dimension<=4, define total derivative operator D=∂t+ΣF_i∂y_i. Compute G_1=F, G_(k+1)=D G_k exactly polynomial for k<=p (p=2..4); verify coefficient differentiation/multiplication identity. For every initial state in Y0, Taylor endpoint enclosure y0+Σ_{k=1}^p h^k G_k(t0,Y0)/k! plus component interval ±M_i h^(p+1)/(p+1)! with M_i=sup |G_(p+1),i| on certified Picard tube T×Y. Thus each step contains exact flow for all prior box states; composition propagates global uncertainty, not just local error. Choose h by width goal/halving and optionally tube refinement; no guarantee target if wrapping. If polynomial growth exceeds terms4096, fallback Euler enclosure; never use initial derivative as entire remainder bound. Max256 steps,16 halving, exact interval proof DAG. Backward steps use transformed t sign separately.

## Derived acceptance keys and adversarial tests
y'=y,y0=1,h=.1,p2: Taylor1.105; Picard Y=[.8,1.2] gives M3≤1.2, error≤.0002; exp(.1)≈1.105170 within [1.1048,1.1052]. y'=t, y0=0,t0=0,p2 exact .005 at h=.1. y'=y² G2=2y³,G3=6y⁴. Reject omitted global propagation, incorrect factorial, derivative polynomial not checked.

## Source and ownership
MAT-ODE-0402 research design gets concrete total derivative implementation; independent theorem review remains.
- crates/kernel/src/validated_taylor_step.rs (proposed path)
- crates/kernel/tests/validated_taylor_step_mat_ode_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
