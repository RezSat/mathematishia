# MAT-SOL-0801 — Exact projection and lifting for regular bivariate polynomial families

v1 | specification_drafted | equations | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0602, MAT-ALG-0803, MAT-ALG-0205. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-003.

## Mathematical contract and implementation algorithm
Input P_i∈Q[x,y], y-degree≤4, x-degree≤4, <=4 nonzero atoms. Require each y-dependent P_i square-free over Q(x)[y] and pairwise coprime there; certify nonzero resultant Res(P_i,∂_yP_i) and pairwise resultants (identically zero -> normalization task or unsupported). Projection include all nonzero leading coefficients in y, these derivative resultants, pairwise resultants and x-only atoms. Isolate real projection roots over Q. On each open x cell no degree drop, no multiple root, no common roots. Real roots of each polynomial vary continuously locally by implicit theorem; cannot appear/disappear without collision or escaping to infinity locally (leading coefficient stays nonzero), so count constant on connected cell; sorted roots define continuous global sections, pairwise order constant by no shared zeros. Choose rational x sample, isolate all y roots over Q; record source root index, multiplicity1, signs from leading coefficients and crossings. On x singleton α, specialize original polynomials in K=Q(α), handle identically zero and degree drop explicitly, isolate all remaining y roots via field Sturm with multiplicity, dedup via gcd and compare; sign sectors by leading sign and parity. Lift open intervals and sections, verify original Boolean sign truth, quantifier stack OR/AND gives x set. Return cell description using indexed root functions, not evaluated approximations. Independent proof review of continuity and exact root count. Cap projection degrees≤32, x cells≤128,total y cells≤1024, algebraic field degree within cap. Partial if any cell unresolved, do not classify full quantifier result.

## Derived acceptance keys, adversarial and boundary cases
∃y:y³−x=0 all x (derivative resultant vanishes at x0 handled section). ∃y:y⁴+x=0 x≤0. ∃y:y³−y=x and y>1 ->x>0. At x=0 for xy−1=0 no y root, degree drop. Pair P=y²−x,Q=y−1 crossing at x1. Reject identically common factor, omitted leading coefficient, nullified zero treated nonzero.

## Source and exclusive proposed ownership
MAT-SOL-0306 broad CAD review retained. This extends regular families only; higher-dimensional projection theorem still open.
- crates/kernel/src/cad_regular.rs (proposed path)
- crates/kernel/tests/cad_regular_mat_sol_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
