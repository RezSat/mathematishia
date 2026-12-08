# MAT-TRN-1002 — Certified Euler constant and real exponential integral Ei

v1 | specification_drafted | transforms | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0601, MAT-NUM-0501, MAT-NUM-0701. Owner manages implementation. Extended scope X-057.

## Mathematical contract and implementation algorithm
γ=lim(H_n−ln n); integral comparison 0<H_n−ln n−γ≤1/n gives enclosure with certified log. For rational x≠0, Ei(x)=γ+ln|x|+Σ_{k≥1}x^k/(k k!), review real PV convention for x>0 and negative-real integral normalization. a1=x,a_(k+1)=a_k x k/(k+1)^2. For |x|/(N+2)<1 tail after N bounded |a_(N+1)|/(1−|x|/(N+2)). Exact sum and outward γ/log, cancellation requires refinement. Differentiate on compact intervals away0, derivative e^x/x; independent normalization proof. Cap |x|16,N4096,n65536 (width may be limited). x0 logarithmic divergence. No asymptotic series treated convergent.

## Derived acceptance keys and adversarial tests
Ei(−1)∈(−1,0) by −∫1∞e^-t/t; Ei1>γ. γ∈[H_n−ln n−1/n,H_n−ln n]. Reject missing constant uncertainty, x0.

## Proposed public route
special.exponential_integral_real (R): argument:Q,width:Q -> enclosure,series_and_constant_error_bounds,branch_status. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/exponential_integral.rs (proposed)
- crates/kernel/tests/exponential_integral_trn_1002.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
