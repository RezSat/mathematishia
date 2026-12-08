# MAT-STA-1001 — Exact binomial confidence interval by certified tail inversion

v1 | specification_drafted | statistics | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0302, MAT-TRN-0602, MAT-NUM-0502. Owner manages implementation. Extended scope X-062.

## Mathematical contract and implementation algorithm
iid Bernoulli model explicit, 0≤k≤n,n≥1, α∈(0,1). Equal-tailed Clopper–Pearson: L=0 if k0 else solve Pr_p(X≥k)=α/2; U=1 if k=n else solve Pr_p(X≤k)=α/2. Rational binomial sums, exact endpoint handling; strict monotonicity on (0,1), rational bisection brackets. Coverage theorem via inversion of exact one-sided tests with rejection mass≤α/2 and union bound, independently review. Report endpoint enclosures, conservative interval [lower(L),upper(U)], model and achieved widths; not posterior probability. Cap n4096,256 bisections, bit/work.

## Derived acceptance keys and adversarial tests
n1,k0,α1/20 ->[0,39/40]; k1 ->[1/40,1]; n2,k1 L=1−sqrt(39/40),U=sqrt(39/40). Reject swapped tails and invalid k.

## Proposed public route
statistics.binomial_confidence (R): successes:N,trials:N,alpha:Q,width:Q,model:S -> endpoint_enclosures,conservative_interval,coverage_certificate. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/binomial_confidence.rs (proposed)
- crates/kernel/tests/binomial_confidence_sta_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
