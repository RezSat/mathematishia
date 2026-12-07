# MAT-ODE-0401 — Real conjugate modes for linear constant-coefficient ODEs

v1 | specification_drafted | ode | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0401, MAT-ODE-0304. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For real polynomial characteristic roots α±iβ, β>0 with verified multiplicity m, include e^(αx)x^j cos βx and sine counterpart j=0..m−1. Pair exact conjugate witnesses, ensure complete degree count including real modes. Verify annihilation by complex shifted operator and real/imag linearity; independence via exponential-polynomial basis theorem, reviewed Wronskian. IVP exact at x0=0 via checked algebraic/symbolic scalar evaluation; if coefficient solve unresolved return basis only. Order≤4, no arbitrary symbolic coefficients.

## Independently derived public keys and adversarial cases
y''+y=0 C cos x+D sin x; y(0)=0,y'(0)=1 ->sin x; (D²+1)^2 modes cos,sin,xcos,xsin. Reject unpaired conjugate or missing repeated mode.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/complex_ode_modes.rs (proposed path)
- crates/kernel/tests/complex_ode_modes_mat_ode_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
