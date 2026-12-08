# MAT-CAL-0501 — Exact rational residue polynomial and rational residue extraction

v1 | specification_drafted | calculus | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0309, MAT-ALG-0205, MAT-ALG-0211. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
After Hermite residual A/B with B monic square-free, deg A<deg B, compute H(z)=Res_x(B,A−z B'). Since B' nonzero at all roots, H roots are residues. For each rational residue r from certified factorization, gcd G_r=gcd(B,A−rB'), monic; verify divides B and identity A−rB'≡0 mod G_r. If all residues rational and ∏G_r=B, primitive Σ r log|G_r(x)| real on source components; verify Σ r G_r'/G_r=A/B exactly. Zero residue groups may correspond removable poles after cancellation, retain source guards. If unresolved nonrational residues, emit verified rational part and residual, no full primitive. Degree≤8 and resultant cap; no complex branch pairing.

## Coordinator-derived public acceptance keys
A=2x,B=x²+1 gives residue1,G=B, ln(x²+1); A=1,B=x(x−1) residues −1 at0,+1 at1, ln|x−1|−ln|x|; A=1,B=x²+1 residues imaginary, unresolved in rational slice. Reject missing factor and forged gcd.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/rational_residue.rs (proposed path)
- crates/kernel/tests/rational_residue_mat_cal_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-057: [logarithmic part by Rothstein–Trager (RT), LRT alternative](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
