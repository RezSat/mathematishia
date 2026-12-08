# MAT-APP-0901 — Exact term-structure cash flows, bond duration and convexity

v1 | specification_drafted | applied | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0101, MAT-APP-0401. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-042.

## Mathematical contract and implementation algorithm
Cash flows C_t≥0 at integer periods t=1..n, rate i>−1 per period or explicit positive discount factors d_t. PV=Σ C_t/(1+i)^t for flat rate; Macaulay duration D_M=Σ t C_t v^t/PV, modified D_mod=D_M/(1+i)=−PV'/PV; convexity PV''/PV=Σ t(t+1) C_t v^(t+2)/PV. PV>0 required. For supplied term structure use PV=Σ C_t d_t, weighted time duration only (modified/convexity require explicit parallel shift model), no implicit annualization. Yield solving from market price as cash-flow IRR, nonnegative flows imply monotone price vs i (strict if any positive), complete unique positive discount root. Verify exact derivatives and timing, rate compounding metadata. n≤360, exact bit caps, no financial recommendation.

## Derived acceptance keys and adversarial tests
zero coupon100 at2,i=.1 PV=10000/121,D_M2,D_mod20/11, convexity600/121; annual coupon5 and redemption100 at1 ->105/(1+i). Reject PV0, mixing rates/timing, yield from arbitrary curve without shift.

## Source and proposed exclusive ownership
Financial math and IRR tasks.
- crates/kernel/src/fixed_income.rs (proposed path)
- crates/kernel/tests/fixed_income_mat_app_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
