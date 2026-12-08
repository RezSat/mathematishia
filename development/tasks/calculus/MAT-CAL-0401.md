# MAT-CAL-0401 — Mixed repeated rational partial fraction decomposition

v1 | specification_drafted | calculus | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0211, MAT-CAL-0309. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Given completely factored D=c∏q_i^m_i over Q with irreducibles degree≤2, divide N/D for polynomial part. For each i compute inverse of D/q_i^m_i modulo q_i^m_i by extended gcd, residue A_i=(N*inverse) mod q_i^m_i; expand A_i in base q_i via repeated exact polynomial divrem to digits deg<deg q_i. Terms digit/q_i^k adjusted for scalar c. Verify exact recomposition with original D, factor pairwise coprime, digit degrees, source exclusions. Integrate only when reviewed elementary primitives available; decomposition independent from primitive. Degree≤16, multiplicity≤8, cap coefficient bits. No unresolved factor silently omitted.

## Independently derived public keys and adversarial cases
1/[(x−1)^2(x+1)] =−1/[4(x−1)]+1/[2(x−1)^2]+1/[4(x+1)]; repeated quadratic 1/(x²+1)^2 stays one term; reject missing term/canceled guard.

## Source and ownership
elementary_integration/partial_fractions.rs existing bounded simple/repeated poles.
- crates/kernel/src/partial_fraction_general.rs (proposed path)
- crates/kernel/tests/partial_fraction_general_mat_cal_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-016: [partial fractions and Hermite reduction (priority #152)](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
