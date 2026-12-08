# MAT-TRN-0601 — Certified positive rational gamma integral by endpoint split and tail bounds

v1 | specification_drafted | transforms | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0402, MAT-NUM-0501, MAT-NUM-0306. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

For rational a>0, first reduce by recurrence Γ(a+1)=aΓ(a) to u∈(0,1] (subtract integer if a>1, multiply factors), bounded |a|<=16, denominator<=64. Define Γ(u)=∫_0∞ t^(u−1)e^-t dt. For ε∈(0,1], initial tail 0<=∫_0^ε<=ε^u/u, exact rational power via certified exp(u log ε) or algebraic nth root. For T>=1, u<=1 so t^(u−1)<=1 and far tail<=e^-T. On [ε,T], continuous positive function evaluate interval powers via exp((u−1)log t), exp(-t), certified interval quadrature. Choose ε=2^-k,T positive integer increasing until both tail bounds small enough, allocate width target among tails, quadrature and recurrence scaling; compute combined interval [L, U+tails]. Verify recurrence multipliers, endpoint inequalities, all integration cells and final width. k<=128,T<=128, leaves<=8192; slow near u≈0 legitimately resource, no approximate claim. No analytic continuation, negative argument or arbitrary complex Γ.

## Acceptance fixtures and failure tests

Γ1=1, Γ2=1, Γ3=2; Γ1/2=sqrtπ exact symbolic cross-check; Γ3/2=Γ1/2/2; near0 diverges as parameter→0 but positive a valid. Reject a0, omitted near0 tail, using t^(u−1)<=1 on t<1, width not attained.

## Source and ownership

Gamma exact integer/half-integer tasks retained; this is certified approximation for positive rational input.
- crates/kernel/src/gamma_enclosure.rs (proposed path)
- crates/kernel/tests/gamma_enclosure_mat_trn_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
