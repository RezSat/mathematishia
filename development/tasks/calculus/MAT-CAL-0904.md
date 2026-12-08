# MAT-CAL-0904 — Checked named special-function primitives and derivative registry

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0901, MAT-TRN-0601, MAT-TRN-0801. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-030.

## Mathematical contract and implementation algorithm
Introduce typed exact named functions only with mathematical definition, domain, branch, derivative and evaluation contract. First erf(x)=(2/√π)∫0^x e^-t² dt entire real; derivative (2/√π)e^-x² by FTC; primitive e^-x²=(√π/2)erf(x), affine argument substitution with nonzero slope. Ei(x) on real x≠0 defined via standard exponential integral branch (review principal-value definition and constant), derivative e^x/x; allow primitive on each component even if numeric Ei evaluator absent, output formal named function only if definition approved. Li(x)=Ei(ln x) on x>0,x≠1, derivative1/ln x. Preserve independently proven non-elementarity classification when applicable; named special function is not elementary. For definite erf use certified normal CDF or series with rigorous error, Ei numeric future. No arbitrary name inserted from pattern matching; verify derivative and guards by typed rule. Cap nodes256.

## Derived acceptance keys and adversarial tests
∫e^-x²=(√π/2)erf x+C; erf0=0; ∫e^(−(2x+1)²)=√π/4 erf(2x+1)+C. ∫e^x/x=Ei x+C separately x<0,x>0; derivative checked. Reject Ei at0, treating special primitive elementary or arbitrary unknown function as verified.

## Source and proposed exclusive ownership
NIST DLMF https://dlmf.nist.gov/7.2 and https://dlmf.nist.gov/6.2 references to review; not claimed opened in this session.
- crates/kernel/src/special_primitives.rs (proposed path)
- crates/kernel/tests/special_primitives_mat_cal_0904.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
