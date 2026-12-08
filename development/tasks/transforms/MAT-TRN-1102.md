# MAT-TRN-1102 — Certified real hypergeometric continuation by Euler integral

v1 | specification_drafted | transforms | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-1101, MAT-TRN-0602, MAT-NUM-0703. Owner assigns execution. Extended scope X-080.

## Mathematical contract and implementation algorithm
For real rational a,b,c,z with c>b>0,z<1, use ordinary 2F1(a,b;c;z)=1/B(b,c−b) ∫0^1 t^(b−1)(1−t)^(c−b−1)(1−zt)^(-a)dt. DLMF §15.6.1 uses normalized F; multiply Γ(c) to recover ordinary convention, verify normalization. All bases positive inside. Bound |1−zt|^(-a) on [0,1] by endpoint maxima of positive base, certified exp/log. For left tail t≤ε≤1/2, bound (1−t)^(c−b−1) by max(1,(1−ε)^(c−b−1)), integrate t^(b−1) exactly bound ε^b/b; right analogous exponent c−b. Interior certified interval quadrature, normalization positive, refine until width. Compare series where |z|<1; outside z≥1 branch not admitted. Cap params abs≤8, denominator64, z≥−16, splits4096, epsilon halvings128. This gives real continuation for z<−1 without claiming complex branch.

## Derived acceptance keys and adversarial cases
2F1(1,1;2;z)=−ln(1−z)/z for z≠0,z<1, value1 at0; z=−1 gives ln2. a0 ->1. Reject c≤b, z≥1, using normalized F missing Γ(c).

## Public operation
special.hypergeometric_euler_real (R): a:Q,b:Q,c:Q,argument:Q,width:Q -> enclosure,normalization_and_tail_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/hypergeometric_euler.rs (proposed)
- crates/kernel/tests/hypergeometric_euler_trn_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
