# MAT-CAL-0302 — Finite Taylor-jet limit evaluation at rational centers

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit expressions built from rational polynomial, sin/cos/exp at arguments with zero constant at rational center; truncated formal series in h=x−a. Recurrences exp u: n v_n=Σ_{j=1}^n j u_j v_{n−j}; sin/cos coupled via S'=u'C,C'=−u'S; v0=1 or S0=0,C0=1. Add/multiply convolution; divide numerator/denominator by first nonzero jet order if found; leading ratio determines finite/zero/signed infinite limits per side. Analytic Taylor theorem on neighborhood and source guards must establish punctured domain; if leading order not detected by cap32 return unknown, not zero. Verify recurrences and leading orders; no arbitrary log branches.

## Independently derived public acceptance keys
sin x/x→1 at0; (exp x−1−x)/x²→1/2; (1−cos x)/x²→1/2; sin x/x² opposite infinities; all zero jet at cap not proof identically zero. Reject source undefined neighborhood.

## Source and ownership
differentiate_expr.rs, limits.rs existing bounded analytic rules; reuse rather than duplicate matching routes.
- crates/kernel/src/analytic_jets.rs (proposed new path)
- crates/kernel/tests/analytic_jets_mat_cal_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
