# MAT-SER-0602 — Shift-dispersion computation and Gosper normal form

v1 | specification_drafted | series | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0402, MAT-ALG-0205, MAT-ALG-0201. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Input reduced ratio r=P/Q∈Q(k), P,Q nonzero. Want r=a/b*c(k+1)/c(k), gcd(a(k),b(k+j))=1 all integers j>=0. Start a=P,b=Q,c=1. Compute nonnegative shift dispersion roots of Res_k(a(k),b(k+j)) in Q[j]; resultant nonzero for nonconstant nonzero a,b since finitely many pairwise root differences; constant case no shifts. Isolate exact integer roots j>=0, including j0. Process largest shift j with h(k)=monic gcd(a(k),b(k+j)) nonconstant. Set a←a/h, b←b/h(k−j), c←c*∏_{i=1}^j h(k−i). Then c(k+1)/c(k)=h(k)/h(k−j); identity preserved. For j0 product empty; removes common factors. Recompute dispersion after each reduction (degree decreases, no new factors). At end verify a,b nonzero, exact cross multiplication r and c ratio, resultant has no nonnegative integer roots; verify all shift candidates exactly not rounded. j≤32, total deg c≤64, input deg≤8, at most degP+degQ eliminations; if shift or bit cap exceeded resource, no non-summability claim. Output normal form and step list. Subsequent polynomial solve uses MAT-SER-0601 and endpoint proof.

## Acceptance fixtures and failure tests

r=k/(k−1): a=b=1,c=k−1 since c(k+1)/c(k)=k/(k−1), j=1. r=(k+2)/k: c=k(k+1), j=2. r=2 constant a2,b1,c1. r=(k+1)/(k+2) no nonnegative shift; keep ratio. Reject sign of shift reversed, missing j=0, resultants zero mishandled, c product wrong.

## Source and ownership

Resultant polynomial interpolation, exact integer root identification and rational polynomial gcd. No claim of creative telescoping yet.
- crates/kernel/src/gosper_normal.rs (proposed path)
- crates/kernel/tests/gosper_normal_mat_ser_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
