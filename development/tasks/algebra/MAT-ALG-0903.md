# MAT-ALG-0903 — Exact rational reconstruction from modular residues with uniqueness bounds

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201, MAT-NTH-0202. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-027.

## Mathematical contract and implementation algorithm
Given M>1, residue r in[0,M), bounds A>=0,B>=1 with 2AB<M, seek reduced a/b, |a|≤A,1≤b≤B,gcd(b,M)=1, a≡r b mod M. Uniqueness: two solutions cross difference divisible M and abs≤2AB<M, so equal. Use extended Euclidean remainder sequence (u0,u1)=(M,r), coefficient v0=0,v1=1 tracking u_i≡r v_i modM. Stop first |u_i|≤A (r0 handled a0,b1); normalize denominator sign, test all bounds, gcd, congruence. Standard rational reconstruction theorem for this stopping criterion requires review; alternatively complete bounded search b=1..B for initial B≤4096: compute centered a residue r b modM; because A<M/2 unique representative, check reduced gcd and bounds. Use exhaustive search as correctness baseline, Euclidean candidate fast path; no candidate from fast path alone proves absence unless theorem reviewed. Return unique or none only after complete search/proof, resource otherwise. Cap M bits256,B≤4096 exhaustive, exact gcd. Used for modular linear solve/factor coefficients; no lossy conversion.

## Derived acceptance keys and adversarial tests
M=101,r=34,A=5,B=5 ->1/3 since3*34=102≡1. M=101,r=67 ->−1/3. r0 ->0/1. M=10,A3,B2 violates 2AB<M; reject uniqueness claim. Denominator nonunit e.g. M6,b2 invalid.

## Source and proposed exclusive ownership
Integer CRT/Bézout tasks and modular reconstruction existing polynomial-specific source; verify reuse.
- crates/kernel/src/rational_reconstruction.rs (proposed path)
- crates/kernel/tests/rational_reconstruction_mat_alg_0903.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
