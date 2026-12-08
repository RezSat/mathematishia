# MAT-TRN-0801 — Certified Riemann zeta and real polylogarithm power series

v1 | specification_drafted | transforms | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0303, MAT-NUM-0501. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-008.

## Mathematical contract and implementation algorithm
For integer s∈[2,16], ζ(s)=Σ_{n>=1}n^-s, exact partial S_N with tail in [(N+1)^(1−s)/(s−1),N^(1−s)/(s−1)] via decreasing integral test. For real rational z with |z|<1 and integer s≥1, Li_s(z)=Σ z^n/n^s, absolute tail after N ≤ |z|^(N+1)/[(N+1)^s(1−|z|)], signed alternating bound optional for z<0. Compute terms iteratively exact rational, stop width or cap N8192. z0 exact0; Li_1(z)=−ln(1−z) under |z|<1 independently verified by derivative and value0; z=1 only s>1 zeta route, s1 divergent; negative z=-1 alternating endpoint optional after theorem. No analytic continuation, complex branch or exact ζ even constants claim without separate identity proof. Width may be slow at s2; partial certified enclosure explicit.

## Derived acceptance keys, adversarial and boundary cases
ζ2 lies between S_N+1/(N+1) and S_N+1/N; known π²/6 independent cross-check, not route proof. Li_1(1/2)=ln2; Li_2(0)=0; ζ1 divergent. Reject |z|>1 convergence, forged tail and unsupported complex continuation.

## Source and exclusive proposed ownership
Research ALG-064/065 provides series context; these elementary tail derivations extend scope.
- crates/kernel/src/zeta_polylog.rs (proposed path)
- crates/kernel/tests/zeta_polylog_mat_trn_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
