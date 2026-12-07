# MAT-ODE-0501 — Finite-mode heat and wave equation solutions

v1 | specification_drafted | ode | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0309, MAT-TRN-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
After reviewed finite-mode PDE theorem, on x∈[0,L], L,κ,c>0 rational, zero Dirichlet. Heat initial finite sine sum A_n sin(nπx/L): u=Σ A_n exp(−κ(nπ/L)²t) sin(...). Wave initial displacement A_n and velocity B_n: u=Σ[A_n cos(ω_nt)+(B_n/ω_n)sin(ω_nt)]sin(...), ω_n=c nπ/L. Verify symbolic derivatives, boundary, initial data exactly; uniqueness only stated regularity via reviewed energy argument, no arbitrary series/forcing. t≥0,≤32 modes, source exact π. Output finite symbolic expression and verified conditions, no numerical PDE approximation.

## Coordinator-derived public acceptance keys
L1 κ1 A1=1 ->e^-π²t sinπx; wave c1,A1=0,B1=π ->sinπt sinπx. Wrong sign or frequency fails PDE, missing mode initial check.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/pde_modes.rs (proposed path)
- crates/kernel/tests/pde_modes_mat_ode_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
