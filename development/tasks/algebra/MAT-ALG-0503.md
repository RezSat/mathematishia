# MAT-ALG-0503 — Rational polynomial factorization scaling by square-free modular lifting tree

v1 | specification_drafted | algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0210. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Extend degree bound only after measured review. For monic square-free integral F and complete good-prime factorization, construct balanced binary tree of factors mod p, each node pair coprime. Lift root to p^k via existing verified pair Hensel; recursively lift child pairs to match lifted parent polynomial at same modulus, prove compatible residue and product at every node. At final precision M>2B from reviewed bound, enumerate subsets of lifted leaves with exact division for splits; no-split only exhaustive under cap. Reuse MAT-ALG-0209 proof and center; compare tree lifting against per-partition lifting. Initial degree≤12, leaves≤12, masks≤2047, k≤existing cap or explicitly reviewed increase; if exceeds work unresolved. Certificate tree products mod M and per-pair lift, factor search coverage.

## Coordinator-derived public acceptance keys
F=(x−1)(x²+1)(x²+2) good p chosen excluding collisions; compare exact product. x⁴+1 irreducible despite some reducible reductions. Reject child modulus mismatch, omitted subset, underbound M.

## Source and exclusive proposed ownership
hensel_lift.rs pair degree cap8 at baseline: resolve approved increase or keep existing cap; no silent widening.
- crates/kernel/src/multifactor_hensel.rs (proposed path)
- crates/kernel/tests/multifactor_hensel_mat_alg_0503.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
