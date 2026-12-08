# MAT-LIN-0803 — Certified matrix exponential by scaling, Taylor and squaring

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-LIN-0701. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-015.

## Mathematical contract and implementation algorithm
For rational square A,n≤8, rational t, B=tA. Use induced infinity norm M=max row sum abs. Choose s≥0 with ||B/2^s||∞≤1. Compute exact matrix Taylor S_N=I+Σ C^k/k!, C=B/2^s, recurrence T_(k+1)=T_k C/(k+1). Tail norm≤M_C^(N+1)/(N+1)! /[1−M_C/(N+2)] by geometric domination. Enclose each entry S_N±tail, square interval matrix s times outward; refine N/precision until all entry widths target or cap. Verify matrix products, norm bound, tail and squaring exponent. Formula exp(B)=exp(C)^(2^s) from same-matrix commuting exponential theorem. Exact nilpotent case T_k=0 gives finite exact polynomial; zero matrix I. No elementwise exp or numerical Jordan. s≤16,N≤128, matrix/bit caps; resource if interval wrapping too wide.

## Derived acceptance keys, adversarial and boundary cases
A=[[0,1],[0,0]],t2 ->I+2A exact; A=diag(1,2),t1 diagonal encloses e,e², offdiag may bounded near0 but exact structural zero if proven. A=0 I. Rotation generator [[0,−1],[1,0]] t1 matches sin/cos enclosures. Reject using scalar abs max instead of induced row norm or missing squaring error.

## Source and exclusive proposed ownership
Prior exact Jordan modes, numerical scalar enclosure; matrix exponential for general finite rational matrix.
- crates/kernel/src/matrix_exp_enclosure.rs (proposed path)
- crates/kernel/tests/matrix_exp_enclosure_mat_lin_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
