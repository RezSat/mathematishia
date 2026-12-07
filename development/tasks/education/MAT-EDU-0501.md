# MAT-EDU-0501 — Checked row-operation and matrix solution teaching traces

v1 | specification_drafted | education | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-EDU-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Generate typed elementary row operations swap, scale by nonzero rational, add multiple of distinct row; each records before/after augmented matrix and row indices. Verify exact replay, invertibility, final RREF pivot properties and complete solution classification; no row scale zero or replacing row by itself multiple incorrectly. Explanation template with bound operands, each trace tied to original A,b, independent affine/null certificate. If trace budget exceeded keep verified result but trace partial; do not fabricate missing operations. n≤8,m≤8,steps≤128.

## Coordinator-derived public acceptance keys
[[1,1|3],[1,−1|1]] subtract R1 from R2, scale −1/2, get x2,y1; inconsistent zero row RHS1 proves none; free variable trace explicit. Reject altered row, invalid zero scale, missing last pivot.

## Source and exclusive proposed ownership
step_records.rs/proof_graph.rs and exact_matrix.rs; separate checked teaching trace.
- crates/kernel/src/matrix_teaching.rs (proposed path)
- crates/kernel/tests/matrix_teaching_mat_edu_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
