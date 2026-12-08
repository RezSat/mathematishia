# MAT-ADV-0802 — Exact finite-field linear algebra and coding-theory syndrome reference

v1 | specification_drafted | advanced | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0501. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-024.

## Mathematical contract and implementation algorithm
Admit matrix over verified F_p or F_{p^d} context from MAT-ALG-0501, use Gaussian elimination with field inverses (nonzero pivots), rank/nullspace/affine solve certificates exactly as Q but coefficients field residues. For linear code generator G k×n full row rank and parity-check H (n−k)×n full row rank with G H^T=0, certify rowspace G=ker H. Encode message m row →mG, syndrome H r^T, codeword iff syndrome zero. Initial single-symbol error decoding for binary code: if syndrome equals unique nonzero column H_j, flip bit j, verify resulting codeword; otherwise unresolved/ambiguous; correctness under declared at-most-one-error assumption only, do not infer actual error count from syndrome. n≤32,k≤16, field degree≤8, work cap. No cryptographic/security claims or general decoding.

## Derived acceptance keys, adversarial and boundary cases
binary repetition code G=(1,1,1),H rows(1,1,0),(0,1,1), r=(1,0,1) syndrome(1,1), flip middle ->111. Invalid G,H rank or GH^T nonzero reject. F2 system x+y=1 affine two solutions.

## Source and exclusive proposed ownership
FiniteFieldPolynomial and extension field draft; new domain-specific matrices.
- crates/kernel/src/finite_field_matrix.rs (proposed path)
- crates/kernel/tests/finite_field_matrix_mat_adv_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
