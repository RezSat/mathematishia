# MAT-NTH-0701 — Exact modular linear systems using Smith form

v1 | specification_drafted | number_theory | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0701, MAT-NTH-0202. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Given A integer, b integer, modulus M≥2, not necessarily prime, solve Ax≡b mod M using certified Smith U,V,D. Set c=Ub modM, z=V^-1 x. For each d_i≠0, g=gcd(d_i,M); if g∤c_i no solution. Else reduce d_i/g invert modulo M/g (if M/g=1, z base0), z_i=z0+(M/g)t, t=0..g−1. Zero rows require c_i≡0, free coordinate z∈Z/M. Map x=V z modM, verify unimodular V invertible modulo M. Return product parameter family and exact count M^free∏g (not enumerate unless count<=4096). Proof bijection and divisibility independent. dimensions<=8, M bit<=128, no field assumptions.

## Derived acceptance keys and adversarial tests
2x≡4 mod6 ->x=2,5; 2x≡1 mod6 empty; 0x≡0 all6; A diag(2,3),b0,M6 count2*3=6. Reject dividing by nonunit or assuming field.

## Source and ownership
Smith form and modular inverse tasks.
- crates/kernel/src/modular_system.rs (proposed path)
- crates/kernel/tests/modular_system_mat_nth_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
