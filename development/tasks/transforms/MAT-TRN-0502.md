# MAT-TRN-0502 — Laplace transforms of real sine/cosine and polynomial derivatives

v1 | specification_drafted | transforms | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0101, MAT-ADV-0301, MAT-TRN-0302. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Unilateral real functions e^(at) cos(bt), e^(at) sin(bt), a,b rational. Integrate complex exponential with s complex, Re(s)>a, derive (s−a)/[(s−a)²+b²], b/denominator via pairing. b=0 sine zero (ROC all) cosine exp. t^n factors via (−1)^n derivative wrt s, justify differentiation under integral for Re(s)>a, n≤8. Inverse for rational denominator irreducible quadratic with repeated powers via conjugate partial fractions once exact embeddings available; first slice simple pair only. Verify forward formulas and ROC, no bilateral/distributional.

## Coordinator-derived public acceptance keys
cos 2t ->s/(s²+4), sin2t ->2/(s²+4), e^t cos0 ->1/(s−1), t cos0 ->1/s². Reject Re(s)≤a evaluation as convergent.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/laplace_trig.rs (proposed path)
- crates/kernel/tests/laplace_trig_mat_trn_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
