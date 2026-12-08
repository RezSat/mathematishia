# MAT-TRN-1101 — Certified generalized hypergeometric series in a bounded convergence disk

v1 | specification_drafted | transforms | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0602, MAT-NUM-0501, MAT-SER-0302. Owner assigns execution. Extended scope X-079.

## Mathematical contract and implementation algorithm
Define pFq(a;b;z)=Σ t_n, t0=1, t_(n+1)=t_n*z ∏(a_i+n)/[(n+1)∏(b_j+n)]. Rational a,b, Gaussian rational z, p≤q+1,p,q≤4. Reject b nonpositive integer initially even if termination could cancel (separate convention). If numerator parameter nonpositive integer series terminates exactly at smallest stop; verify denominator nonzero. Nonterminating: choose N so n≥N, each |a_i+n|≤n+A (A=max|a|), each |b_j+n|≥n−B (B=max|b|), n>B. Bound ratio ≤|z| n^(p−q−1)(1+A/n)^p/(1−B/n)^q ≤ρ*(1+A/N)^p/(1−B/N)^q for n≥max(1,N) and |z|≤ρ, p≤q+1. If p≤q include sharper N^(p−q−1) factor to permit |z|>1. Once bound r<1, tail after N ≤|t_(N+1)|/(1−r); enclose complex components separately. p=q+1 requires |z|<1 unless terminating; no boundary or analytic continuation. N≤4096, params bit caps. NIST DLMF §§15.2,16.2 define reference series; independently review exact tail.

## Derived acceptance keys and adversarial cases
0F0(z)=exp z; 1F0(1;;z)=1/(1−z) for |z|<1; 2F1(−2,1;1;z)=(1−z)²; at z=0 value1 if admitted. Reject b0, nonterminating |z|≥1 p=q+1.

## Public operation
special.hypergeometric_series (C): upper:Vec,lower:Vec,argument:Cq,width:Q -> complex_enclosure_or_exact,tail_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/hypergeometric_series.rs (proposed)
- crates/kernel/tests/hypergeometric_series_trn_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
