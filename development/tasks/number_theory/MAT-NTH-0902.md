# MAT-NTH-0902 — Prime sieve, arithmetic functions and exact divisor enumeration

v1 | specification_drafted | number_theory | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0301, MAT-NTH-0203. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-035.

## Mathematical contract and implementation algorithm
For n positive with complete certified factorization ∏p^e, τ(n)=∏(e+1), σ_k(n)=∏Σ_{j=0}^e p^(kj) for integer k0..8, φ(n)=∏p^(e−1)(p−1), μ(n)=0 if any e>1 else (−1)^#primes. n1 τ=σ=φ=μ=1. Enumerate positive divisors by Cartesian exponent products only after count≤4096, sorted exact. Verify multiplicative formulas and factor certificate; unresolved factors -> partial/unsupported no exact functions except proven special cases. Sieve primes up to N≤10^6: boolean array, mark composites from p² for p≤sqrtN, verify each marked proper divisor or sieve replay, each unmarked no prime divisor≤sqrt by induction. Native memory cap, checked p²; no prime count analytic formula.

## Derived acceptance keys and adversarial tests
n12=2²*3: τ6,σ1=28,φ4,μ0, divisors1,2,3,4,6,12. n30 μ−1,φ8. N10 primes2,3,5,7. Reject n0, partial factorization treated complete.

## Source and proposed exclusive ownership
Integer factor tasks and exact scalar budget.
- crates/kernel/src/arithmetic_functions.rs (proposed path)
- crates/kernel/tests/arithmetic_functions_mat_nth_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
