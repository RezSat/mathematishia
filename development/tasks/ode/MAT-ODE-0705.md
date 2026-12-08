# MAT-ODE-0705 — Riccati reduction with verified particular solution

v1 | specification_drafted | ode | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0310, MAT-CAL-0601. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For y'=a(x)y²+b(x)y+c(x) rational coefficients on connected interval and supplied particular rational y_p, verify y_p'−a y_p²−b y_p−c=0 with domain guards. Set y=y_p+1/u (other than y_p); derivative gives u'+(2a y_p+b)u=−a. Solve by verified linear integrating factor or formal integral, require u≠0 on chosen component. Include y_p separately. Under continuous coefficients, local uniqueness means non-particular solution cannot cross y_p within common interval, so representation complete locally on each nonzero difference component. No general search for y_p or global maximal interval; a=0 dispatch linear. Check reconstruction and IVP u0=1/(y0−y_p(x0)) if nonzero, else particular. degree<=4, nodes<=4096.

## Derived acceptance keys and adversarial tests
y'=y²−1, y_p=1 ->u'+2u=−1, u=C e^-2x−1/2, plus y=1; y_p=−1 gives another representation. y'=y², y_p=0 ->u'=−1,y=1/(C−x) plus0. Reject false particular, u0=0, lost equilibrium.

## Source and ownership
Existing rational derivative and first-order ODE task.
- crates/kernel/src/riccati.rs (proposed path)
- crates/kernel/tests/riccati_mat_ode_0705.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
