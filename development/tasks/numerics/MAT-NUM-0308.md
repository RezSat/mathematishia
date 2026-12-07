# MAT-NUM-0308 — Numerical conditioning and backward-error contract

v1 | research_required | numerics | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0304, MAT-NUM-0302. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Define residual r=b−Ax and scaled backward error ||r||/(||A||||x||+||b||), zero denominator explicit. Exact rational reference A inverse norm bounds forward error ||A^-1||||r||; approximate interval A use verified approximate inverse R with q=||I−RA||<1 giving ||A^-1||≤||R||/(1−q). Distinguish condition estimates vs certificate. Decide backend, norm, error propagation and stable solve thresholds before implementation; size≤32.

## Independently derived public keys
A=diag(1,1/1000),b=(1,1),x=(1,999),residual(0,1/1000),error1,condition1000. Reject q≥1 and singular inverse.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- development/architecture/MAT-NUM-0308.md (proposed path)
Deliver reviewed theorem, exact representations, conditions, proof/counterexamples, resource and termination policy and concrete follow-on implementation slices. No production implementation or mathematical completion claim.

## Public integration and acceptance
Specify future Rust/CLI/Python contract and limitations. Independent mathematical review required.

## Research
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
