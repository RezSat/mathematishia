# MAT-ALG-0401 — Certified complex rectangular root isolation with bounded splitting

v1 | specification_drafted | algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0302, MAT-ADV-0301. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
After reviewed winding-count design, take square-free monic Q(i)[z] polynomial degree≤8. Strict rational Cauchy bound B=2+max(|Re a_j|+|Im a_j|) after monic normalization; root norm<B. Count full square via argument principle, require count=degree. Queue rational rectangles with positive root count; bisect longest side, choose rational cut within middle half whose edge has no root (at most degree forbidden cut coordinates; try degree+1 distinct cuts). Verify child counts sum parent and zero-count children discarded; stop when count1 and both widths≤target. Pairwise disjoint interior and no boundary roots, global count equals sum. For multiplicity, square-free factor decomposition and exact per-factor root counts. Cap4096 boxes, degree8, check bits and widths; if no valid split or budget, partial with unresolved boxes or refusal, never fake completeness. Certificate includes boundary nonzero and winding proofs, tree of partitions and leaf counts.

## Independently derived public keys and adversarial cases
z²+1, squares around ±i separate; z² repeated root0 multiplicity2 via decomposition; z³−1 count3 globally; root on initial candidate cut x=0 requires alternative; reject overlapping boxes, missed zero count, wrong winding sign.

## Source and ownership
real_root_isolation.rs only real; reuse reviewed MAT-ALG-0302 and complex rational arithmetic.
- crates/kernel/src/complex_roots.rs (proposed path)
- crates/kernel/tests/complex_roots_mat_alg_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## v2 dependency refinement
Prerequisite MAT-ALG-0601 now supplies the explicit bounded algorithm previously left at design level. Use it and verify its evidence before implementation. No readiness promotion.
