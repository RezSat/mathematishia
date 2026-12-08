# MAT-APP-1202 — Exact rational discrete filters, convolution and BIBO stability

v1 | specification_drafted | applied | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0901, MAT-SER-0501, MAT-ALG-0401. Owner assigns execution. Extended scope X-111.

## Mathematical contract and implementation algorithm
Causal LTI difference y[n]+Σ_{j=1}^p a_j y[n−j]=Σ_{j=0}^q b_j x[n−j], zero prehistory or explicit state. a0 normalized1; exact rational recurrence, finite impulse response prefix, linear convolution for FIR via direct or verified FFT/NTT. Transfer H(z)=B(z^-1)/A(z^-1), preserve convention and ROC; rational reduction cancels common factors for input-output transfer, internal realization stability distinct. Causal BIBO stable iff all poles of reduced H(z) inside unit circle (proper rational causal, theorem review); use exact complex root isolation/modulus sign, poles on circle unstable unless canceled, uncertain boundary not guessed. For z^-1 polynomial roots outside unit circle equivalent (ignore factors at infinity and zero), handle FIR denominator constant stable. n≤4096,p,q≤16, work caps.

## Derived acceptance keys and adversarial cases
y[n]=x[n]+(1/2)y[n−1], impulse1,1/2,1/4 stable pole1/2; y[n]=x[n]+y[n−1] unstable pole1; FIR moving average (x[n]+x[n−1])/2 stable. Reject circular convolution treated linear or canceled internal mode stability.

## Public operation
signal.rational_filter (Q): denominator:Vec,numerator:Vec,input:Vec,prehistory optional -> output:Vec,transfer_function,causal_stability_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/digital_filter.rs (proposed)
- crates/kernel/tests/digital_filter_app_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
