# MAT-TRN-1104 — Complex Hurwitz zeta with certified absolutely convergent tail

v1 | specification_drafted | transforms | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-1103, MAT-NUM-0602. Owner assigns execution. Extended scope X-082.

## Mathematical contract and implementation algorithm
For s=σ+iτ rational complex, σ>1, a>0 rational, ζ(s,a)=Σ_{n≥0}(n+a)^−s using real ln positive base. Evaluate each term exp(−σ ln(n+a))*(cos(τ ln(n+a))−i sin(...)) outward. Tail after n=0..N−1 ≤ (N+a)^−σ+∫_N∞(x+a)^−σ dx = (N+a)^−σ+(N+a)^(1−σ)/(σ−1). (Can use tighter integral from N−1 if positive.) Bound tail absolute, both components ±. For real σ positive terms use lower0 upper tail, optionally integral lower. Verify recurrence ζ(s,a)=a^-s+ζ(s,a+1) cross-check and ζ(s,1) equals ordinary zeta on σ>1. Cap σ≤16, |τ|≤16,a∈[1/16,16], N≤8192; no analytic continuation yet; near σ1 width may fail.

## Derived acceptance keys and adversarial cases
ζ(2,1)=ζ2; ζ(2,2)=ζ2−1; conjugate symmetry; σ≤1 unsupported not divergent for continued function. Reject complex exponent magnitude using τ or dropping tail.

## Public operation
special.hurwitz_zeta (C): s:Cq,a:Q,width:Q -> complex_enclosure,tail_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/hurwitz_zeta.rs (proposed)
- crates/kernel/tests/hurwitz_zeta_trn_1104.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
