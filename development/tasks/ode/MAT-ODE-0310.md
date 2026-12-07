# MAT-ODE-0310 — Variable-coefficient linear integrating-factor solution

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0306. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
On connected interval continuous rational p,q with checked P'=p, μ=e^P>0, y=μ^-1(C+∫μq). Formal integral allowed with explicit derivative semantics, not elementary solved claim. Verify μ'=pμ, product rule, original equation, generality via difference homogeneous. IVP use integral from x0 and μ(x0)y0; no crossing singularities. Initial p,q polynomials degree≤4.

## Independently derived public keys
y'+2xy=0 C e^-x²; y'+y=1 1+C e^-x; p=1/x on x>0 only, μ=x if admitted. Reject missing constant.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/linear_variable_ode.rs (proposed path)
- crates/kernel/tests/linear_variable_ode_mat_ode_0310.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
