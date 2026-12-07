# MAT-NTH-0202 — Integer modular inverse and signed modular exponentiation

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 88; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Scope Z/mZ with integer m>=2 (modulus1 deliberately excluded here to avoid zero-ring unit ambiguity; CRT handles m=1 separately). Input a,e arbitrary bounded Integer, signed exponent. Inverse: call MAT-NTH-0201 for gcd(a,m), g=1 iff invertible by Bezout. Canonical inverse u mod m, verify a*u mod m=1 and witness. If g>1 return NonUnit{g,Bezout}; g divides both, so no inverse since would imply g|1. Negative exponent requires invertibility, replace base by inverse and exponent by |e|. e=0 returns canonical1 even a=0 as empty product in residue ring (not a claim about real 0^0). Square-and-multiply: r=1, b=a mod m, n=|e|; while n>0, divrem n by2, if rem1 r=(r*b) mod m, if next n>0 b=b² mod m, n=q; loop invariant r b^n ≡ initial_base^initial_exponent (adjust update sequencing; when n=0 b irrelevant). Verify bit decomposition and every modular multiply/reduction via exact quotient identity, r range 0..m−1. No modular division except units. Limit exponent bits<=4096, modulus bits<=min(ctx.max_scalar_bits,2048), at most 8192 modular multiplications, cumulative work/bit caps including products before reduction. No constant-time or security claims, not crypto key operations.

Keys: inverse(3,11)=4; inverse(−3,11)=7; 6 mod9 nonunit g3; 2^10 mod17=4 (2^4=16≡−1, 2^8≡1); 3^(−2) mod11=5 (4²=16≡5); (−2)^3 mod5=2; 0^0 mod7=1 by empty product; 0^(−1) mod7 nonunit. Reject m<=1, forged inverse, omitted exponent bit, negative exponent on nonunit, wrong modulus, overbudget; compare a and a+km results, multiplication exponent law when defined.

## Proposed owned paths
- crates/kernel/src/integer_congruence.rs
- crates/kernel/tests/integer_modular_power.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
