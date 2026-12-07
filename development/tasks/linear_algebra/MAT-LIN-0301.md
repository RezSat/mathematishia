# MAT-LIN-0301 — Independent exact rank and affine linear-system certificates

v1 | specification_drafted | linear_algebra | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Reuse ExactMatrix::rref, rank, determinant, inverse, solve; audit existing verification and fill only missing proof routes. For rank r provide nonzero r-minor and n−r independent kernel vectors N with AN=0 (rank lower/upper); handle r=0 and empty kernel by explicit representation. Unique solution Ax=b and rank n; affine x0+N t requires complete independent null basis; inconsistent witness y^TA=0,y^Tb≠0 from elimination row operations. Inverse AB=BA=I. If row trace requested replay each invertible swap/scale/add, check RREF. Dimension≤16, cumulative work, no duplicate kernel if existing verifier proves same.

## Independently derived public acceptance keys
A=[[1,2],[2,4]], b=(3,6) rank1, x0=(3,0), N=(-2,1); b=(3,7) inconsistent y=(-2,1). Inverse [[2,1],[5,3]]=[[3,−1],[−5,2]], det1. Reject omitted kernel direction or dependent basis.

## Source and ownership
exact_matrix.rs audited native methods, public matrix routes.
- crates/kernel/src/matrix_certificates.rs (proposed new path)
- crates/kernel/tests/matrix_certificates_mat_lin_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
