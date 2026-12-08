# MAT-TRN-1103 — Certified complex gamma on a right-half-plane bounded slice

v2 | specification_drafted | transforms | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0602, MAT-NUM-0501, MAT-TRN-0601, MAT-NUM-0303. Owner assigns execution. Extended scope X-081.

## Mathematical contract and implementation algorithm
For z=a+ib Gaussian rational, a>0, Γ(z)=∫_0∞ exp((z−1)ln t−t)dt with real ln t. Magnitude t^(a−1)e^-t. Reduce a to u∈(0,1] by integer shifts, Γ(z+k)=∏(z+j)Γ(z), choose forward/back exact complex recurrence; for a>1 subtract until positive u, multiply factors, for a≤0 noninteger shift right and divide nonzero factors; poles exactly nonpositive real integers. Near0 integral norm≤ε^u/u; far T≥1 norm≤e^-T. Interior enclose exp((u−1)ln t−t) times cos(b ln t),sin(b ln t) using certified real intervals; quadrature component range times length, tail disk converted rectangular. Verify analytic definition and recurrence by integration by parts on Re>0 and unique meromorphic continuation theorem for shifted points. a,b abs≤8, denominators≤32, cap ε halvings128,T≤128,cells8192. Resource if oscillation/width fails. No complex log Γ branch.

## Derived acceptance keys and adversarial cases
Γ(1)=1,Γ(1/2)=√π,Γ(conj z)=conj Γ(z); Γ(1+i)=i Γ(i) by shift; Γ(−1) pole. Reject using |t^{ib}|≠1, pole division or claimed precision without tail.

## Public operation
special.gamma_complex (C): argument:Cq,width:Q -> complex_enclosure_or_pole,integral_and_recurrence_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/complex_gamma.rs (proposed)
- crates/kernel/tests/complex_gamma_trn_1103.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Dependency reconciliation
Certified trigonometric interval evaluation of b ln(t) is a mandatory prerequisite; use its reviewed bounded argument reduction and refuse unresolved range.
