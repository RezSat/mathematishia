# MAT-ODE-0701 — Verified vector polynomial Picard existence and endpoint enclosure

v1 | specification_drafted | ode | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0308, MAT-NUM-0501, MAT-MVC-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Extend scalar Picard slice to system y'=F(t,y), polynomial Q, d<=4. Given initial box Y0, time T=[t0,t0+h], candidate box Y, compute interval component F_i(T,Y), M_i=max abs endpoints. Prove Y0_i+[-hM_i,hM_i]⊂Y_i (for forward time can use [0,h]F_i enclosure tighter). Jacobian J_ij=∂F_i/∂y_j interval, L=max row Σ sup|J_ij|; hL<1. Banach contraction on continuous paths in closed Y with fixed initial value (sup norm), maps box into itself, unique solution for every initial y∈Y0. Endpoint box Y0+h F(T,Y). Refine tube Y←Y∩(Y0+[0,h]F(T,Y)), retaining original existence proof and verifying containment; repeat bounded. Propagate with new endpoint box, adaptive h halving if no enclosure; keep certified interval of time and all states. For uncertain initial value report union enclosure not unique path. Caps d4,deg4,steps256,halvings16,refinements16, exact intervals and cumulative.

## Derived acceptance keys and adversarial tests
Harmonic oscillator x'=v,v'=−x, initial(1,0),h=1/10,Y=[4/5,6/5]×[-1/5,1/5]; hM_x=1/50,hM_v=3/25 fit; L=1,hL<1. Endpoint x∈[49/50,51/50],v∈[-3/25,-2/25]. Constant F=(1,−2) exact. Reject hL≥1, insufficient tube, single trajectory claimed for uncertain box.

## Source and ownership
Multivariate derivatives and exact interval evaluator; previous scalar Picard retained.
- crates/kernel/src/vector_picard.rs (proposed path)
- crates/kernel/tests/vector_picard_mat_ode_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
