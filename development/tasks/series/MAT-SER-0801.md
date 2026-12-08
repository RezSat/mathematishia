# MAT-SER-0801 — Certified analytic Taylor remainder and radius for rational generating functions

v1 | specification_drafted | series | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0302, MAT-ALG-0401, MAT-NUM-0501. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-007.

## Mathematical contract and implementation algorithm
Given reduced rational F(z)=P/Q with Q(0)!=0, formal coefficients by recurrence. Radius of convergence = min |pole| over all complex roots of Q, or ∞ if Q constant, by analytic theorem (independent review). Verify complete complex roots, compare squared moduli with exact algebraic real representation or refine certified boxes; if tie unresolved can report conservative lower radius enclosure, not exact minimum identity. For rational real x with |x|<certified radius, truncated T_N and exact residual P−Q T_N divisible by x^(N+1). On interval |x|≤r with Q nonzero and |Q|≥m>0 (certified by interval/Bernstein or sign), |F−T_N|≤r^(N+1)*sup|S|/m where S=(P−QT_N)/x^(N+1). Alternative evaluate exact at point. Formal order alone not analytic convergence. Degree≤8,N≤64, root and interval caps. Poles canceled before radius, preserve original function holes distinct from analytic continuation.

## Derived acceptance keys, adversarial and boundary cases
1/(1−x) radius1, coefficients1, remainder x^(N+1)/(1−x). 1/(1+x²) radius1 due ±i; at x=1 convergence of series fails despite function defined. (x−1)/(x−1) reduced constant entire but source hole at1 retained. Reject nearest real root instead of complex pole, radius from unresolved factor.

## Source and exclusive proposed ownership
Formal series and complex isolation tasks; analytic continuation explicitly separate.
- crates/kernel/src/analytic_series_radius.rs (proposed path)
- crates/kernel/tests/analytic_series_radius_mat_ser_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
