# MAT-APP-0402 — Affine temperature units and dimensional algebra

v1 | specification_drafted | applied | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0102. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Represent dimension integer vector and unit conversion scale plus offset for absolute temperature only. Canonical absolute K=a*x+b, differences scale only; forbid adding two absolute temperatures, multiplying offset units or treating °C as linear dimension without explicit Kelvin conversion. Absolute−absolute yields delta, absolute+delta yields absolute. Linear dimension product adds exponents, rational powers only if integer dimension exponents after multiplication. Verify conversion exact and compatible dimensions. Cap seven base dimensions, exponent abs≤32.

## Independently derived public keys and adversarial cases
0°C=27315/100 K; 32°F=0°C; 10°C difference=10K difference=18°F difference; 20°C−10°C=10 delta°C; 20°C+10°C invalid. Reject offset applied to differences.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/affine_units.rs (proposed path)
- crates/kernel/tests/affine_units_mat_app_0402.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
