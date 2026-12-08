# MAT-ALG-1104 — Modular exact rational linear solve with reconstruction certificate

v1 | specification_drafted | algebra | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0903, MAT-NTH-0301, MAT-LIN-0301. Owner assigns execution. Extended scope X-069.

## Mathematical contract and implementation algorithm
For nonsingular square rational A,b clear denominators rowwise to integer M,v, record positive row scalings and verify. For each distinct verified prime p not dividing det M (test rank modp), solve M x=v modp exactly via finite-field elimination; skip singular prime (not evidence original singular). CRT residues coordinate-wise; use rational reconstruction with proven bounds or candidate bounds. Hadamard: |det M|≤∏ row ℓ2 norms≤∏ row ℓ1 norms B; numerator Cramer bound A_i from replacing column i with v, use max bound. Reduced rational solution numerators/denominators ≤ these bounds. Once modulus>2AB and denominator primes avoided, unique reconstruction; alternatively early candidate accepted only after exact Mx=v plus full-rank witness (one invertible modp suffices). If no good prime cap, use exact solver or unresolved, never singular. Verify original equation, prime witnesses, CRT and rank. n≤32 subject exact caps, primes≤32, reconstruction fast candidate + exact verify. No timing superiority claim before benchmark.

## Derived acceptance keys and adversarial cases
M=[[2,1],[1,2]],v=(1,0) ->(2/3,−1/3), skip p3. M singular no modular full rank, fallback rank proof. Row denominator clearing tested. Reject candidate satisfying modular only.

## Public operation
matrix.modular_solve (Q): matrix:Mat,rhs:Vec -> solution:Vec,rank_and_reconstruction_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/modular_linear_solve.rs (proposed)
- crates/kernel/tests/modular_linear_solve_alg_1104.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
