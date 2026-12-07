# MAT-ALG-0402 — Finite quotient field embeddings via exact evaluation

v1 | specification_drafted | algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0301, MAT-ALG-0212. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Existing abstract Q[α] field with irreducible modulus f; attach selected real root witness α for embedding. Element represented polynomial h degree<deg f, evaluated at α via Horner selected-root arithmetic; verify arithmetic homomorphism using f(α)=0 and exact remainder identities. Identity/equality across representations via canonical selected real root or certified comparison, not field ID alone. For inverse use existing modular inverse and verify h·g≡1 mod f; embedding injective by irreducibility. No arbitrary complex embedding or primitive-element tower in slice. Degree≤8 and cumulative resultant cap; if arithmetic degree growth exceeds cap refuse but retain abstract exact element.

## Independently derived public keys and adversarial cases
Q[α], α²=2 positive, h=1+α, inverse α−1, product1; negative embedding maps same h to1−sqrt2 distinct. f reducible or wrong root selected reject; α+α=2α verified.

## Source and ownership
algebraic_extension.rs CertifiedAlgebraicField/element; quadratic_field.rs selected embeddings.
- crates/kernel/src/embedded_field.rs (proposed path)
- crates/kernel/tests/embedded_field_mat_alg_0402.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
