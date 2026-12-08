# MAT-SOL-0402 — Certified monotone mixed transcendental root brackets

v1 | specification_drafted | equations | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301, MAT-NUM-0303, MAT-NUM-0305. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
On finite rational interval [a,b], admit differentiable elementary f composed of rational polynomial, exp/log/sin/cos with certified interval evaluator and checked derivative. Require entire-domain definedness and derivative enclosure strictly positive or negative; sign-changing endpoint enclosures prove unique root. Bisect with exact rational midpoints, refine evaluation precision if sign uncertain; exact zero only from proof, never tolerance. If midpoint sign unresolved, interval Newton with derivative proof or resource refusal; maintain existence bracket. For global real solution set no claim beyond admitted interval; no sign change with monotonicity and strict endpoint signs can prove empty. Cap128 splits,16 precision refinements per evaluation.

## Independently derived public keys and adversarial cases
f=e^x−2 on [0,1] unique root ln2 (e>2 via series); x+sin x on [−1/2,1/2] derivative≥1 and root0 exact; x²−2 on interval crossing derivative0 not this theorem. Reject branch log x across0, sample-only monotonicity.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/transcendental_bracket.rs (proposed path)
- crates/kernel/tests/transcendental_bracket_mat_sol_0402.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-038: [root finding and certified uniqueness](../../research/17_NUMERICAL_METHODS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
