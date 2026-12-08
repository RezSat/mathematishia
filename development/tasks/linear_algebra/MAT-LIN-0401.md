# MAT-LIN-0401 — Fraction-free determinant and modular reconstruction certificates

v1 | specification_drafted | linear_algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-NTH-0101. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For square rational A n≤16 clear positive row denominators D_i, integer matrix B. Bareiss recurrence B_ij←(pB_ij−B_ikB_kj)/d with d previous pivot, row swaps and sign; exact division checked, zero pivot column singular. det A=sign*last pivot/∏D_i. Optional modular determinant via residues at distinct verified primes, Hadamard L1 bound H=∏row L1; CRT modulus>2H gives unique centered det, verify all residues and bound. Separate modular rank lower bound not upper. Cap n16, bits/work; compare existing determinant and preserve behavior.

## Independently derived public keys and adversarial cases
[[2,1],[5,3]] det1; [[0,1],[1,0]] det−1; singular duplicate rows0; rational diag(1/2,1/3) det1/6. Reject inexact Bareiss division or CRT modulus≤2H.

## Source and ownership
exact_matrix.rs determinant existing; implement only new certificate/efficiency.
- crates/kernel/src/bareiss.rs (proposed path)
- crates/kernel/tests/bareiss_mat_lin_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
