# MAT-CAL-0602 — Algebraic logarithmic residue trace certificate without explicit root splitting

v1 | specification_drafted | calculus | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0501, MAT-ALG-0402, MAT-ALG-0211, MAT-LIN-0301. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Scope exact formal logarithmic primitive for proper A/B∈Q(x), B square-free monic. Factor H(z)=Res_x(B,A−zB') into distinct monic irreducibles h with multiplicities m. For each h form K=Q[t]/h; compute monic G_h(x)=gcd(B,A−t B') in K[x], verify Bézout and divisions. For each h, deg_x G_h must equal m (degree of pole group for each conjugate), and Σ deg h * deg G_h=deg B. Define formal LogTrace(h,G) = Σ_{σ:K→C} σ(t) Log(σ(G)(x)), interpreted locally on simply connected pole-free complex region with independently chosen analytic logs; no global principal log assertion. To certify derivative in Q(x), compute r_h=t G'_h/G_h in K(x); represent multiplication-by-r_h on K(x) using basis1,t,...; trace sum diagonal rational functions. Compute inverse of G_h in K(x) as linear system over Q(x) (or EGCD over Q(x)[t]), checked determinant nonzero; verify trace identity Σ trace=A/B exactly by cross multiplication. Use source exclusions even if residue0. Output new typed formal primitive (not ordinary Expr) plus derivative certificate; real-valued conversion separate. Degree B≤6, extension degree≤6, symbolic matrix≤6, polynomial degree cap32; resource/unsupported if trace arithmetic exceeds caps. Proof field trace equals sum over embeddings by separability char0; logarithmic derivative valid locally away from zeros. No explicit root ordering or numerical complex log needed for derivative.

## Acceptance fixtures and failure tests

A=B'=2x,B=x²+1 gives h=t−1,G=B, trace derivative2x/B. A=1,B=x²+1 gives h=t²+1/4, degG1, trace1/B. A=1,B=x²−2 residues ±1/(2√2), h=t²−1/8, trace1/B. A=0 yields zero primitive but source B exclusions retained. Reject wrong G, missing conjugate, degree coverage false, arbitrary global Log branch.

## Source and ownership

algebraic_extension.rs, polynomial_residue.rs, resultant and polynomial symbolic inverse drafts. MAT-CAL-0310 remains theorem/representation review; this provides executable exact trace subproblem.
- crates/kernel/src/residue_trace.rs (proposed path)
- crates/kernel/tests/residue_trace_mat_cal_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-057: [logarithmic part by Rothstein–Trager (RT), LRT alternative](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
