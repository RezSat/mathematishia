# MAT-CAL-0603 — Certified real primitive from conjugate rational-complex pole pairs

v1 | specification_drafted | calculus | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0304, MAT-CAL-0402. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

For square-free real rational A/B and certified complete poles a∈Q or u±iv∈Q(i), v>0, compute exact residues r=A(a)/B'(a). Real poles r real ->r ln|x−a| on source components. Complex pair residue r=c+id at u+iv and conjugate. Sum fractions = [2c(x−u)−2dv]/[(x−u)²+v²]. Real primitive c ln((x−u)²+v²)−2d atan((x−u)/v), check derivative and positivity of quadratic. Verify all conjugate pairings, complete root multiplicity1, exact rational recomposition, source guard retention. With Hermite derivative part add R; unsupported nonrational poles remain formal LogTrace. No use of principal complex log to assert global real equality. Degree≤8, pairs≤4, rational exact.

## Acceptance fixtures and failure tests

1/(x²+1): residue at i=−i/2, c0,d−1/2 ->atan x. 2x/(x²+1): c1,d0 ->ln(x²+1). (x+1)/(x²+1): c1/2,d−1/2 ->1/2 ln(x²+1)+atan x. 1/(x−2) ->ln|x−2|, two components. Reject pairing wrong signs and absent pole.

## Source and ownership

Uses complex rational residue kernel; exact real derivative rules and MAT-CAL-0402.
- crates/kernel/src/real_residue_pair.rs (proposed path)
- crates/kernel/tests/real_residue_pair_mat_cal_0603.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-057: [logarithmic part by Rothstein–Trager (RT), LRT alternative](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
