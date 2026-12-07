# MAT-ADV-0304 — Repeated rational complex residues and contour sums

v1 | specification_drafted | advanced | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0101, MAT-ADV-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
For Q(i) rational N/D, selected rational-complex pole a, D=(z−a)^mH,H(a)≠0, m≤8. Expand N(a+w)/H(a+w) truncated mod w^m via exact series recurrence, coefficient w^(m−1) residue; actual pole order from numerator valuation, removable if≥m. Contour rectangle CCW: integral2πi sum residues only with verified complete denominator roots and no boundary poles, all rational-complex roots initially; unresolved factors block full value. Verify Taylor product and orientation; no branch cuts/principal value.

## Independently derived public keys
1/(z−1)^2 residue0; z/(z−1)^2 residue1; 1/(z²+1) residues −i/2 at i,+i/2 at −i; only i enclosed integralπ. Reject missed pole or boundary pole.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/residues.rs (proposed path)
- crates/kernel/tests/residues_mat_adv_0304.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
