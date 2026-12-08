# MAT-TRN-0602 — Regularized incomplete beta and gamma CDF enclosures

v1 | specification_drafted | transforms | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0601, MAT-NUM-0501. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Beta B(a,b)=Γ(a)Γ(b)/Γ(a+b)>0, a,b positive rationals<=16. Incomplete B_x=∫_0^x t^(a−1)(1−t)^(b−1)dt, x∈[0,1]. At 0/1 use exact 0/B. For x<=1/2 and ε<x, near0 integral <=C ε^a/a with C=max(1,(1−x)^(b−1)) bounded outward; integrate [ε,x] by interval evaluator and adaptive quadrature, divide by positive B enclosure. For x>1/2 use symmetry I_x(a,b)=1−I_(1−x)(b,a) (choose direct lower/upper tail when requested). For gamma P(a,x)=∫_0^x t^(a−1)e^-t/Γ(a), a>0,x>=0; near0 bound ε^a/a, finite remainder quadrature; for direct upper Q(a,x) integrate [x,T] plus far tail bound: choose integer m>=max(a−1,0), T>=max(1,x), t^(a−1)<=t^m for t>=T, ∫_T∞ t^m e^-t=e^-T Σ_{j=0}^m m! T^j/j!. If x=0 Q=1; ensure denominators positive and clamp via known [0,1]. Allocate tolerance including normalization; if relative tail precision requested verify lower>0 and width<=relative*lower, otherwise not attained. Caps a,b<=16,x<=128, ε halvings128, T<=256, leaves8192. Verify all tail bounds, monotonicity theorem, symmetry and regularization, no default f64 special-function call.

## Acceptance fixtures and failure tests

I_x(1,1)=x; I_1/2(2,2)=1/2; I_1/4(1,2)=7/16; P(1,x)=1−e^-x, Q(1,x)=e^-x; Q(2,x)=e^-x(1+x). Reject x>1 beta, x<0 gamma, near0 bound misuse, zero normalization interval, complement cancellation mislabeled exact.

## Source and ownership

MAT-STA-0304 tail design now gets concrete positive-real implementation path.
- crates/kernel/src/incomplete_functions.rs (proposed path)
- crates/kernel/tests/incomplete_functions_mat_trn_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
