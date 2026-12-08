# MAT-TRN-1003 — Real zeta continuation on (0,1) through Dirichlet eta

v1 | specification_drafted | transforms | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0801, MAT-NUM-0501. Owner manages implementation. Extended scope X-058.

## Mathematical contract and implementation algorithm
For rational s>0,s≠1, η(s)=Σ(-1)^(n−1)n^-s alternating, consecutive partial sums enclose; compute each via outward exp(−s ln n), include arithmetic error. ζ=η/(1−2^(1−s)) for s>1 by absolute grouping, for 0<s<1 only after independent analytic continuation theorem review. Refine denominator until excludes0, exact sign from s−1. s1 pole; s≤0 unsupported. Cap n8192,s≤16,denominator64, near pole target may fail. No direct divergent zeta sum or general complex continuation.

## Derived acceptance keys and adversarial tests
ζ(1/2)<0 by η positive and negative denominator; ζ2>1; η1=ln2 but ζ1 pole. Crosscheck integer series. Reject omitted tail and pole division.

## Proposed public route
special.zeta_positive_real (R): argument:Q,width:Q -> enclosure_or_pole,continuation_and_tail_certificate. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/zeta_eta.rs (proposed)
- crates/kernel/tests/zeta_eta_trn_1003.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
