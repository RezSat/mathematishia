# MAT-NUM-0601 — Certified arbitrary-precision atan via range reduction and alternating series

v1 | specification_drafted | numerics | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0201, MAT-NUM-0302, MAT-NUM-0102. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Rational x. Odd symmetry. For x>=0: if x>1 use atan x=π/2−atan(1/x); for y∈[1/2,1] use atan y=π/4+atan((y−1)/(1+y)) (principal branch proof both angles in appropriate range); then |z|<=1/2. Series atan z=Σ(-1)^k z^(2k+1)/(2k+1), remainder bounded by next absolute term; choose n by requested enclosure width after adding π intervals. For rational interval [a,b] monotone evaluate endpoints, output enclosure; exact x0 gives0, x1 symbolic π/4 and certified interval. Native exact rational arithmetic, outward dyadic final rounding. N<=1024, exponent/bit caps, max16 refinements; no direct asin/acos until MAT-TRI-0601. Verify transformations, signed remainder, π cert and achieved precision.

## Acceptance fixtures and failure tests

atan0=0; atan1=π/4; atan(−1)=−π/4; atan2+atan(1/2)=π/2; atan(1/2) between 11/24 and 223/480 (z−z³/3, +z⁵/5). Reject x>1 reciprocal wrong sign, use atan addition outside branch, forged tail.

## Source and ownership

Numerics exact π and dyadic tasks.
- crates/kernel/src/atan_enclosure.rs (proposed path)
- crates/kernel/tests/atan_enclosure_mat_num_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
