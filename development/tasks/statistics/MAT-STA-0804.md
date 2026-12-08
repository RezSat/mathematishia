# MAT-STA-0804 — Exact autocovariance, AR forecasting and time-series stationarity checks

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0501, MAT-STA-0402, MAT-ALG-0401. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-022.

## Mathematical contract and implementation algorithm
Finite equally spaced rational observations x0..x_(N−1), sample mean, autocovariance γ_k=Σ_{t=k}^{N−1}(x_t−mean)(x_(t−k)−mean)/N (biased convention explicitly; alternative N−k named separately), autocorrelation γ_k/γ0 if nonzero. AR(p) model x_t=c+Σ φ_i x_(t−i)+ε_t with supplied coefficients, innovation mean0; deterministic forecast recursively from last p values, no parameter fitting claim. Stationarity of causal AR requires roots of 1−Σ φ_i z^i all outside unit circle; use complete complex root isolation and exact modulus bounds, boundary root equality requires exact proof or unresolved. Forecast error variance for independent innovations variance σ²: ψ0=1,ψ_j=Σ φ_i ψ_(j−i), variance σ² Σ_{j=0}^{h−1}ψ_j². No ARMA fitting, seasonal irregular time or causal inference. N≤4096,p≤8,h≤128, root cap.

## Derived acceptance keys, adversarial and boundary cases
AR1 φ1/2,c0,last4 forecasts2,1,1/2; σ²1 horizon2 variance1+1/4=5/4; characteristic root2 stationary. φ1 unit root nonstationary, φ2 root1/2 not causal stationary. Constant series autocorrelation undefined. Reject ignoring mean or unit-circle ambiguity.

## Source and exclusive proposed ownership
Recurrence and complex roots; time-series capability beyond original headings.
- crates/kernel/src/time_series.rs (proposed path)
- crates/kernel/tests/time_series_mat_sta_0804.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-020: [exact finite sequences and sums](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
