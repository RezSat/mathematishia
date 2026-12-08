# MAT-NUM-0803 — Exact cubic spline construction and verified interpolation properties

v1 | specification_drafted | numerics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-NUM-0106. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-017.

## Mathematical contract and implementation algorithm
Rational nodes x0<...<xn, y_i rational, n=1..16 intervals. Natural spline second derivatives M0=Mn=0, interior h_(i−1)M_(i−1)+2(h_(i−1)+h_i)M_i+h_i M_(i+1)=6[(y_(i+1)−y_i)/h_i−(y_i−y_(i−1))/h_(i−1)]. Solve tridiagonal exact (strict diagonal dominance positive h ensures nonsingular), per interval S_i(x)=M_i(x_(i+1)−x)^3/(6h_i)+M_(i+1)(x−x_i)^3/(6h_i)+(y_i−M_i h_i²/6)(x_(i+1)−x)/h_i+(y_(i+1)−M_(i+1)h_i²/6)(x−x_i)/h_i. Verify interpolation, C1/C2 joins, natural boundary M endpoints, exact piecewise derivatives/integrals. No extrapolation unless explicit separate policy, no error bound to unknown function. Clamped variant uses given endpoint derivative and modified first/last rows (separate acceptance). n≤16, exact bit cap.

## Derived acceptance keys, adversarial and boundary cases
nodes(0,0),(1,1) linear S=x; nodes(0,0),(1,1),(2,0): M1=−3, S0=3x/2−x³/2, S1 reflected. C1 derivative0 at1, integral each5/8 total5/4. Reject duplicate nodes, nonnatural endpoint, extrapolation assumed exact.

## Source and exclusive proposed ownership
Exact polynomial interpolation, piecewise calculus and linear solve.
- crates/kernel/src/cubic_spline.rs (proposed path)
- crates/kernel/tests/cubic_spline_mat_num_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
