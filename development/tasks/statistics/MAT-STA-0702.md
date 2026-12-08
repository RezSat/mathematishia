# MAT-STA-0702 — Finite Markov chains and exact stationary/absorbing analysis

v1 | specification_drafted | statistics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-SER-0501, MAT-STA-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Finite n<=16 row-stochastic Q matrix P, entries>=0,row sums1, initial row distribution π0. k-step π=π0P^k via exact exponentiation, verify stochasticity and multiplication trace. Stationary solve (P^T−I)π_col=0, Σπ=1, π>=0. If unique rational linear solution and nonnegative, return unique; if affine, return complete linear constraints intersect simplex (do not give arbitrary basis as all valid probabilities). For absorbing chains declared transient set T and absorbing singleton rows, prove every transient reaches absorbing state via positive-probability graph path; finite chain implies eventual absorption (uniform positive lower probability over ≤n steps). Partition Q=P_TT,R=P_TA, solve (I−Q)N=I verified; absorption probabilities N R, expected steps N1. Check row sums1/nonnegative, exact identities. No limiting distribution claim from stationary if periodic; convergence requires reviewed irreducible/aperiodic proof separately. k<=1e6 bits, exact cap.

## Derived acceptance keys and adversarial tests
P=[[1/2,1/2],[0,1]], initial state0, k2 ->(1/4,3/4), stationary(0,1), expected absorption2. P=[[0,1],[1,0]] stationary(1/2,1/2) but sequence oscillates. I stationary all simplex. Reject row sum≠1, closed transient class, negative probabilities.

## Source and ownership
ExactMatrix and graph connectivity tasks.
- crates/kernel/src/markov_chain.rs (proposed path)
- crates/kernel/tests/markov_chain_mat_sta_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
