# MAT-NTH-0901 — Exact continued fractions and Pell equation fundamental solutions

v1 | specification_drafted | number_theory | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ARI-0301, MAT-NTH-0201. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-034.

## Mathematical contract and implementation algorithm
For positive nonsquare integer D, continued fraction sqrt D using m0=0,d0=1,a0=floor sqrt D; m'=d a−m,d'=(D−m'^2)/d exact positive, a'=floor((a0+m')/d'); track periodic state (m,d,a), stop at repeated state, standard sqrt period theorem review. Convergents p_i=a_i p_(i−1)+p_(i−2), q_i similarly with p_-2=0,p_-1=1,q_-2=1,q_-1=0. For period L, minimal positive solution x²−D y²=1 at index L−1 if L even, 2L−1 odd; negative Pell −1 exists iff L odd, fundamental at L−1. Verify identity and period/minimality theorem, do not claim minimality by merely first found if search truncated. All positive +1 solutions powers (x1+y1√D)^k under theorem; explicit k≥1 family, other signs separately. D perfect square degenerate solve via factorization or unsupported, D≤10^6, period≤4096, integer bit cap. For rational continued fraction use Euclidean floor and finite convergents separately.

## Derived acceptance keys and adversarial tests
D2 period1, +1 fundamental(3,2), −1(1,1); D3 period2, +1(2,1), −1 none; D5 +1(9,4), −1(2,1). Reject square D4, incomplete period no none claim, wrong index.

## Source and proposed exclusive ownership
Exact integer root and divrem; Pell theorem primary review required.
- crates/kernel/src/pell.rs (proposed path)
- crates/kernel/tests/pell_mat_nth_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
