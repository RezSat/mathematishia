# MAT-ADV-0801 — Exact complex polynomial argument, residues and analytic differentiation checks

v1 | specification_drafted | advanced | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0301, MAT-ADV-0304, MAT-NUM-0602. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-023.

## Mathematical contract and implementation algorithm
For polynomial F(z)=Σ c_k z^k∈Q(i)[z], exact derivative Σ k c_k z^(k−1) and analytic all C by power rule. For supplied real polynomial U(x,y),V(x,y), check Cauchy–Riemann U_x=V_y,U_y=−V_x coefficient identities; if hold everywhere, polynomial u+iv holomorphic (C1), recover F(z) by restricting y0: coefficients U(x,0)+iV(x,0), verify substitution z=x+iy reproduces U,V exactly. If identities fail, provide rational witness point or report nonholomorphic as function globally (pointwise CR alone not enough general differentiability). For rational complex functions source denominator nonzero, quotient derivative, pole order/residue prior tasks; no complex log analyticity across cut. Cap degree8, terms256, exact arithmetic.

## Derived acceptance keys, adversarial and boundary cases
z² gives U=x²−y²,V=2xy, CR true, derivative2z. conjugate z U=x,V=−y CR false. U=x²,V=y² CR not identity. F=1/z derivative−1/z² on z≠0. Reject checking CR at single point as global.

## Source and exclusive proposed ownership
Existing derivative rules and Gaussian rational polynomial arithmetic.
- crates/kernel/src/complex_analysis_checks.rs (proposed path)
- crates/kernel/tests/complex_analysis_checks_mat_adv_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
