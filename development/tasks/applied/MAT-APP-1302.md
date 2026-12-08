# MAT-APP-1302 — Exact multi-state actuarial expected cash flows and reserves

v1 | specification_drafted | applied | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0702, MAT-APP-0501. Owner assigns execution. Extended scope X-148.

## Mathematical contract and implementation algorithm
Finite states n≤8, duration-indexed row-stochastic rational transition P_t, discount v_t>0, per-state start-of-period premium/benefit c_t(i) signed cash outflow and transition end benefit b_t(i,j), terminal benefit V_N(i). Backward prospective reserve V_t(i)=c_t(i)+v_t Σ_j P_t(i,j)[b_t(i,j)+V_(t+1)(j)]. Verify exact recursion and independent forward expectation: distribution π_(t+1)=π_t P_t, PV=Σ discounted start/transition payments+terminal, equals π0·V0. Premium unknown scalar linear c_t=c0−P a_t, solve V0 equivalence if premium annuity denominator>0; zero conditioning explicit. Include mortality/surrender/maturity as named states, not regulatory or pricing advice. t≤120, exact bits/work, time and sign conventions.

## Derived acceptance keys and adversarial cases
two states alive/dead with death prob1/5 then1/4, no interest, death benefit100 and premiums due alive -> prior P=200/9. All absorbing dead no future premiums, reserve0 if no payments. Reject row sums≠1 or payment timing mismatch.

## Public operation
actuarial.multistate_reserve (Q): transitions:[Mat],discounts:Vec,start_cashflows:[Vec],transition_cashflows:[Mat],terminal:Vec,initial:Vec -> reserves,expected_present_value,recursion_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/multistate_actuarial.rs (proposed)
- crates/kernel/tests/multistate_actuarial_app_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
