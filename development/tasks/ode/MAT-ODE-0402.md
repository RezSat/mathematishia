# MAT-ODE-0402 — Certified higher-order Taylor IVP step design

v1 | research_required | ode | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0308, MAT-SER-0302. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For polynomial vector f(t,y), derive jets y_(k+1)=coeff_k f(t0+h,Σ y_j h^j)/(k+1). For interval initial data use outward coefficient arithmetic; require Picard existence rectangle and rigorous bound on (p+1)st derivative using interval automatic differentiation on entire trajectory (not just initial jet). Endpoint Taylor remainder ≤M h^(p+1)/(p+1)!, adaptive h/order and wrapping error; review interval dependency and stability, stiff cases explicitly unsupported. Deliver order p≤8,dims≤4, independent linear exact reference and theorem review.

## Independently derived public keys and adversarial cases
y'=y,y0=1 series1+h+h²/2; error bounded by exp(h)h³/6; harmonic oscillator preserves energy only approximately unless certified method; reject local truncation estimate as global certificate.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- development/architecture/MAT-ODE-0402.md (proposed path)
Deliver independently reviewed theorem and counterexamples, precise representations and typed result, resource and failure semantics, and split bounded follow-on implementation specs. No implementation or solved claim until decision reviewed.

## Acceptance and interface
Include future Rust, CLI, Python exposure and distribution implications, independent proof review and exact fixture derivations.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
