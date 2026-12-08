# MAT-STA-0301 — Finite probability spaces, conditional probability and Bayes

v1 | specification_drafted | statistics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Finite enumerated outcomes with rational nonnegative mass summing exactly1, unique IDs. Events sets of IDs; P(A|B)=P(A∩B)/P(B) only P(B)>0. Bayes via verified partition H_i disjoint exhaustive, denominator Σ P(E∩H_i) positive; return posterior vector, zero-prior terms0, no undefined conditional on zero prior computed. For rational random variable X, E[X^k]=Σ p x^k k≤8, variance E[X²]−E[X]² nonnegative. Verify sums and event membership. Cap1024 outcomes, 32 partition elements, exact budgets.

## Independently derived public acceptance keys
P(H)=1/10,P(E|H)=9/10,P(E|¬H)=1/5 ->posterior1/3 (9/100 over27/100); conditional on zero mass undefined; fair {0,1} mean1/2,var1/4. Reject negative or unnormalized masses.

## Source and ownership
MAT-STA-0102 binomial PMF; no general finite probability module established.
- crates/kernel/src/finite_probability.rs (proposed new path)
- crates/kernel/tests/finite_probability_mat_sta_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
