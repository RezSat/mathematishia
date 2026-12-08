# MAT-NTH-0301 — Deterministic recursive primality certificates

v1 | specification_drafted | number_theory | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0202, MAT-NTH-0203. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Pratt/Lucas proof n≥2: base2, certified complete factorization n−1=∏q^e, witness a with a^(n−1)≡1 mod n and gcd(a^((n−1)/q)−1,n)=1 each q. For any prime divisor p, order divisible by n−1, hence p≥n => prime. Verify strictly decreasing recursion, factor product and modular checks. Search a≤1024, factoring may fail -> unknown; proper divisor proves composite. Cap128 bits,256 nodes, cumulative budget, no probable prime as proven.

## Independently derived public keys
n7,a3, q2,3; n15 divisor3; 561 composite despite Fermat. Reject incomplete n−1 factors or cyclic cert.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/prime_certificates.rs (proposed path)
- crates/kernel/tests/prime_certificates_mat_nth_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
