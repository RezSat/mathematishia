# MAT-TRI-0601 — Certified inverse trigonometric functions from sqrt and atan

v1 | specification_drafted | trigonometry | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRI-0401, MAT-NUM-0601, MAT-NUM-0102. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

For rational x∈[-1,1], asin endpoints ±π/2 exact symbolic, interior atan(x/sqrt(1−x²)), sqrt positive certified rational enclosure; refine denominator until >0, interval division and monotone atan. acos=π/2−asin x, principal [0,π], endpoints exact. For atan2(y,x), x>0 atan(y/x), x<0 add π if y>=0 else subtract π (range (−π,π], y=0 negative axis π); x=0,y>0 π/2,y<0 −π/2; origin undefined. Certified interval evaluation for exact rational inputs only; algebraic input via separate enclosure with proven sign/domain. For inverse-angle comparisons to rational π multiples, if interval separation fails, use exact known-angle identity only when certified, otherwise unknown; no false equality from precision. ≤16 refinement attempts, bits/work caps. Triangle angle via atan2(nonnegative sin magnitude,cos) using exact squared values; SSA ambiguity enumerated MAT-TRI-0401.

## Acceptance fixtures and failure tests

asin(1/2)=π/6 only if exact special-angle proof, else enclosure; acos0=π/2; atan2(1,−1)=3π/4, atan2(0,−1)=π, atan2(−1,0)=−π/2; asin2 undefined. Reject wrong quadrant and negative-axis ambiguity.

## Source and ownership

PiMultiple and periodic trig existing; approximation separate from symbolic exact family.
- crates/kernel/src/inverse_trig_enclosure.rs (proposed path)
- crates/kernel/tests/inverse_trig_enclosure_mat_tri_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
