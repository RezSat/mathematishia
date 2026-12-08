# MAT-OPT-0401 — Certified LP infeasibility and unboundedness witnesses

v1 | specification_drafted | optimization | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0101, MAT-LIN-0301. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For max c^Tx s.t. Ax≤b, x unrestricted, infeasibility witness y≥0, A^T y=0,b^Ty<0 by Farkas. Unbounded witness feasible x0 and direction d with Ad≤0,c^Td>0, ray x0+td. Verify exact rational signs and products. Provide bounded search for witnesses via auxiliary small LP with normalization b^Ty=−1 or c^Td=1 only when existing solver supports required bounds; else witness verification only. No claim missing witness means feasible/bounded. m≤24,n≤8.

## Independently derived public keys and adversarial cases
x≤0,−x≤−1, y=(1,1) proves infeasible; max x with −x≤0, x0=0,d=1 unbounded; wrong direction fails. Reject no base feasibility or negative dual multiplier.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/lp_witness.rs (proposed path)
- crates/kernel/tests/lp_witness_mat_opt_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-036: [linear programming contract](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
