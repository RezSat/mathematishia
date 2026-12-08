# MAT-ODE-0309 — Bounded PDE separation and verification research

v1 | research_required | ode | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0304, MAT-TRN-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Choose initial heat equation u_t=κu_xx, x∈[0,L], κ,L>0, zero Dirichlet, finite sine initial expansion. Derive finite modes e^(−κ(nπ/L)^2 t) sin(nπx/L), verify PDE and boundaries, initial reconstruction; uniqueness via energy integral E'≤0 for sufficiently smooth difference with zero initial/boundary. Extend later wave equation and Poisson; no general PDE solver. Specify typed variables, initial/boundary data, regularity and mode count. Primary theorem review and exact π/exp representation; output explicit bounded implementation spec.

## Independently derived public acceptance keys
u(x,0)=sinπx on L=1, κ=1 ->e^(−π²t)sinπx; wrong sign exponent fails PDE; nonzero boundary invalid. Reject arbitrary initial function without expansion/convergence proof.

## Source and ownership
Reuse existing Integer/Rational, DomainExpression and EvaluationContext; inspect the pinned source tree and existing API/tests before implementation. No dedicated implementation claimed from file names alone.
- development/architecture/MAT-ODE-0309.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
