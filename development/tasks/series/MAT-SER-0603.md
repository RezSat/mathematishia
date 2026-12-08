# MAT-SER-0603 — Certified finite-support binomial recurrence and telescoping verifier

v1 | specification_drafted | series | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0101, MAT-SER-0401. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Admit summands polynomial factors times binomial(n,k), n≥0 integer,k∈Z with binomial=0 outside0..n. Typed shift identity Σ_{i=0}^r p_i(n)t(n+i,k)=G(n,k+1)−G(n,k), r<=3, p_i Q[n] degree<=4, G rational polynomial factor times base binomial with explicitly shifted indices. Verify identity on interior by factorial ratios after clearing only proved nonzero denominators; for finitely many moving boundary offsets k near0 or n+i evaluate separate symbolic binomial identities (including small n exceptional strata). Verify G finite support or exact boundary values, sum gives recurrence for S_n. Prove uniqueness of recurrence from initial exact sums and p_r(n)≠0 for all n>=N via certified sign/root test. Return recurrence plus verified initial terms, closed form only if candidate satisfies same recurrence and initials; no heuristic guessed expression. n symbolic but boundary proof exact; cap 8 shifted terms, degree≤16, offset≤4.

## Acceptance fixtures and failure tests

Pascal identity C(n+1,k)=C(n,k)+C(n,k−1) -> S_(n+1)=2S_n, S0=1, S_n=2^n. Weighted sum k C(n,k)=n C(n−1,k−1) gives n2^(n−1) for n≥1, n0=0. Reject cancellation by k=0, omitted boundary, recurrence leading coefficient vanishing at n0, insufficient initials.

## Source and ownership

Use exact binomial and polynomial identities; general WZ search remains research.
- crates/kernel/src/binomial_telescoping.rs (proposed path)
- crates/kernel/tests/binomial_telescoping_mat_ser_0603.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
