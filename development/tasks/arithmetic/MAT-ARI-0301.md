# MAT-ARI-0301 — Checked rational division and exact integer nth roots

v1 | specification_drafted | arithmetic | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
For a=p/q,b=r/s canonical with q,s>0, b≠0, divide via cross-cancel gcd(|p|,|r|),gcd(q,s), then normalize sign; verify result*b=a. Integer kth root n≥0,k=2..64, binary search m such m^k≤n<(m+1)^k, upper 2^ceil(bitlen(n)/k); compare powers by checked multiplication with early cutoff. Exact iff equality; negative radicand allowed odd k for exact root only. Rational kth root exact iff canonical numerator and denominator perfect kth powers. Budget iterations≤bit length and existing scalar cap. Reuse exact_sqrt; no arbitrary symbolic radicals.

## Independently derived public keys
(-6/35)/(9/14)=−4/15; cube root −27=−3; floor sqrt15=3; fourth root16/81=2/3; sqrt2 nonrational; divide0 undefined. Reject k0, negative even and forged m.

## Source and proposed ownership
mathema/src/number/integer.rs and rational.rs.
- crates/kernel/src/exact_scalar.rs (proposed path)
- crates/kernel/tests/exact_scalar_mat_ari_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
