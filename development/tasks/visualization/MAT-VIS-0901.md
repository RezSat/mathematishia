# MAT-VIS-0901 — Validated vector-field streamline visualization data

v1 | specification_drafted | visualization | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0701, MAT-ODE-0702, MAT-VIS-0303. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-045.

## Mathematical contract and implementation algorithm
For polynomial vector field F:R² or R³→R^d, streamline through rational seed solves x'(t)=F(x(t)), parameter time not arc length. Use validated vector Picard/Taylor with explicit finite time interval and viewport; output sequence of certified tube boxes, endpoint boxes and representative samples, status per segment. Stop when whole enclosure leaves viewport, source undefined or resource; if tube intersects boundary but not entirely outside, flag uncertainty, do not infer exact exit time. Zero field at seed equilibrium constant verified, no normalization divide0. Backward streamline solve −F with forward parameter, orientation metadata. Multiple seeds independent, no intersections claim unless uniqueness and common parameter conditions proven. Cap seeds≤16,steps≤256 each shared budget, output boxes limit. No consumer graphics/UI.

## Derived acceptance keys and adversarial tests
F=(-y,x),seed(1,0) trajectory circle, certified tube contains sin/cos exact reference; F=0 stays seed; near viewport edge ambiguous exit flagged. Reject joining unresolved time gap or exact trajectory claim from sample.

## Source and proposed exclusive ownership
Validated ODE and vector plot data.
- crates/kernel/src/streamlines.rs (proposed path)
- crates/kernel/tests/streamlines_mat_vis_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-042: [discontinuity-aware explicit function plots](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
