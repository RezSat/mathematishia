# MAT-TRN-1001 — Real gamma continuation and reciprocal gamma at poles

v1 | specification_drafted | transforms | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0601, MAT-NUM-0701. Owner manages implementation. Extended scope X-056.

## Mathematical contract and implementation algorithm
For rational x≤0, nonpositive integers are Γ poles. Otherwise k=−floor(x), u=x+k∈(0,1), Γ(x)=Γ(u)/∏_{j=0}^{k−1}(x+j). Exact nonzero factors, sign by parity, outward interval division. Reciprocal gamma at poles equals0 by reviewed entire-reciprocal theorem; elsewhere invert only enclosure excluding0. Positive arguments existing routine. Review recurrence continuation and pole semantics, no complex extension. Cap |x|32,denominator64,k32; report attained width or resource.

## Derived acceptance keys and adversarial tests
Γ(−1/2)=−2√π; Γ(−3/2)=4√π/3; Γ0 pole, reciprocalΓ(−2)=0. Reject near-integer rounding or wrong sign.

## Proposed public route
special.gamma_real_continuation (R): argument:Q,reciprocal:B,width:Q -> enclosure_or_pole,recurrence_certificate. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/gamma_real_continuation.rs (proposed)
- crates/kernel/tests/gamma_real_continuation_trn_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
