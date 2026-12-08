# MAT-ALG-0501 — Finite extension field arithmetic over Fp

v1 | specification_drafted | algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0101, MAT-ALG-0102. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Field context (p, monic irreducible f∈Fp[x],deg 2..8), p admitted existing prime field; validate irreducibility via existing Rabin criterion and witness. Elements canonical residue deg<f. Add/multiply mod f, inverse via polynomial EGCD over Fp with gcd1; verify remainder identity h*g≡1. Frobenius a→a^p via pow_mod, verify a^(p^d)=a theorem; embeddings explicit context equality, no coercion across different moduli. p≤existing cap, exponent bits≤256, degree≤8; no arbitrary finite-field isomorphism. Reuse existing field polynomial operations.

## Coordinator-derived public acceptance keys
F2[t]/(t²+t+1): t²=t+1, t^-1=t+1,t³=1; four elements; modulus t²+1 reducible reject. Cross-field ops fail, zero inverse undefined.

## Source and exclusive proposed ownership
finite_field.rs, finite_field_factorization.rs audited; new extension context.
- crates/kernel/src/finite_extension.rs (proposed path)
- crates/kernel/tests/finite_extension_mat_alg_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
