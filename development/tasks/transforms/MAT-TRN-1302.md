# MAT-TRN-1302 — Certified real log-gamma by recurrence and Stirling remainder

v1 | specification_drafted | transforms | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0601, MAT-SER-1102, MAT-NUM-0301. Owner assigns execution. Extended scope X-139.

## Mathematical contract and implementation algorithm
For rational x>0, shift y=x+k≥8. Stirling logΓ(y)=(y−1/2)ln y−y+1/2 ln(2π)+Σ_{r=1}^{p−1} B_{2r}/[2r(2r−1)y^(2r−1)]+R_p. For positive real y, reviewed enveloping property: R_p same sign as first omitted term and magnitude ≤|B_{2p}|/[2p(2p−1)y^(2p−1)] (cite/verify DLMF §5.11 before implementation). Then logΓ(x)=logΓ(y)−Σ_{j=0}^{k−1}ln(x+j), outward arithmetic. For Γ use exp of enclosure if requested within cap; log representation avoids huge overflow. Choose p≤12,k≤128, precision refinement; asymptotic series not assumed convergent, pick actual bound. Exact x1,2 logΓ0 optional known. Compare prior positive gamma integral. No complex loggamma branch.

## Derived acceptance keys and adversarial cases
logΓ(1)=0, logΓ(2)=0, logΓ(1/2)=lnπ/2; y large first omitted B2 term positive. Reject x≤0 and unreviewed asymptotic bound.

## Public operation
special.log_gamma_real (R): argument:Q,width:Q -> enclosure,shift_and_stirling_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/log_gamma_stirling.rs (proposed)
- crates/kernel/tests/log_gamma_stirling_trn_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
