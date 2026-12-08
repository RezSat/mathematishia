# MAT-APP-1301 — Certified European option pricing formulas and no-arbitrage model checks

v1 | specification_drafted | applied | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0303, MAT-NUM-0501, MAT-APP-0901. Owner assigns execution. Extended scope X-147.

## Mathematical contract and implementation algorithm
Mathematical Black–Scholes–Merton model, not investment recommendation. S,K>0,T>0,σ>0,r,q rational continuous rates; d1=[ln(S/K)+(r−q+σ²/2)T]/(σ√T),d2=d1−σ√T. C=S e^-qT Φ(d1)−K e^-rT Φ(d2), P=K e^-rT Φ(−d2)−S e^-qT Φ(−d1). Evaluate certified log/exp/sqrt/CDF intervals, refine cancellation, verify put-call parity interval and bounds max(0,S e^-qT−K e^-rT)≤C≤S e^-qT; use bounds only with reviewed theorem. T=0 exact payoff; σ=0 deterministic discounted payoff with forward S e^(r−q)T, no division0. Delta and gamma optional with exact model derivatives and certified normal density, not implied vol unless monotone vega theorem and bisection separate. Cap params within numeric backend. No American, stochastic vol or market data.

## Derived acceptance keys and adversarial cases
S=K=100,T0 call/put0; S110,K100,T0 call10; r=q=0,S=K implies C=P; σ0 deterministic. Reject negative volatility or claiming market price guarantee.

## Public operation
finance.european_option_model (R): spot:Q,strike:Q,time:Q,volatility:Q,rate:Q,dividend_rate:Q,width:Q -> call_put_enclosures,model_and_parity_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/option_math.rs (proposed)
- crates/kernel/tests/option_math_app_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
