# MAT-CAL-0804 — Exact real integration of bounded rational trigonometric functions

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRI-0301, MAT-CAL-0401, MAT-CAL-0402. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-006.

## Mathematical contract and implementation algorithm
For rational expression R(sin x,cos x,tan x), substitute t=tan(x/2), sin=2t/(1+t²),cos=(1−t²)/(1+t²),tan=2t/(1−t²), dx=2dt/(1+t²). Lower to exact rational in t preserving original translated guards; integrate via rational primitive; compose on each chart x∈((2k−1)π,(2k+1)π), t covers R strictly. Verify derivative t'= (1+t²)/2 and transformed rational identity, branch restrictions and chart index. The omitted odd π points are not necessarily original singularities; report chart-local primitives only, and if original defined there, global component extension requires matching limits/constants across adjacent charts (separate follow-on); do not falsely claim those points excluded from original function. Degree≤8 after substitution, expression caps, unsupported residual explicit.

## Derived acceptance keys, adversarial and boundary cases
∫sin x dx=−cos x (or rational t equivalent); ∫dx/(1+cos x)=tan(x/2) on original domain oddπ excluded; ∫dx/(2+cos x) ->(2/√3)atan(t/√3) locally, original defined oddπ so chart-only note. Reject factor2 error, treating all oddπ original poles, canceled tan poles.

## Source and exclusive proposed ownership
Trig identity and real rational integration tasks; actual symbolic engine templates may already cover simpler cases, reuse.
- crates/kernel/src/rational_trig_integral.rs (proposed path)
- crates/kernel/tests/rational_trig_integral_mat_cal_0804.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
