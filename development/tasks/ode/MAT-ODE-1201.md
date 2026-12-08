# MAT-ODE-1201 — Validated scalar delay differential equation by method of steps

v1 | specification_drafted | ode | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0702, MAT-NUM-0501. Owner assigns execution. Extended scope X-108.

## Mathematical contract and implementation algorithm
Retarded scalar y'(t)=a y(t)+b y(t−τ)+p(t), rational a,b,τ>0, polynomial history φ on [−τ,0], continuity y0=φ(0). On [0,τ], delayed term known polynomial, solve exact first-order linear ODE or certified interval. For initial exact slice a=0, each step y polynomial by integrating b previous polynomial shifted by τ +p, choose integration constant at left endpoint; verify derivative and continuity at joints, initial history, delay argument in previous certified segment. Extend a≠0 only when previous segment representation exp-polynomial closed under shift and linear integration, or validated ODE with interval history tube; no advance beyond verified segments. τ rational, segments≤16, degree≤32 and expression cap. Distinguish derivative discontinuities at joints, history compatibility not required for continuous solution but record. No advanced neutral/state-dependent delay.

## Derived acceptance keys and adversarial cases
y'=y(t−1),φ=1 on[-1,0]: y=1+t on[0,1], next y=2+(t²−1)/2 on[1,2] (derivative t); at2=7/2. b0 ordinary ODE. Reject using current y in place delayed or missing history.

## Public operation
ode.delay_linear_steps (R): a:Q,b:Q,delay:Q,history:Poly,forcing:Poly,segments:N -> piecewise_solution,history_and_join_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/delay_steps.rs (proposed)
- crates/kernel/tests/delay_steps_ode_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
