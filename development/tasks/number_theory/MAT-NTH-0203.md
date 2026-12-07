# MAT-NTH-0203 — Complete bounded positive integer prime factorization

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 79; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Scope signed nonzero Integer with |n|<=10^12 and existing bit limits. Return sign unit ±1, increasing distinct positive primes with exponent>=1, optional unresolved cofactor. ±1 empty factorization, 0 invalid (no finite unique prime product). No probabilistic prime claim. Deterministic trial division: n=|original|, d=2 then odd d=3,5,...; while d*d<=n, repeatedly divide exactly by d, emit count if positive, increment d; final n>1 prime because no divisor <=sqrt(n) remains. Why emitted d prime: all lower prime divisors of d would already be removed from residual, contradiction. Composite trial candidates harmless. Certificate verifier checks product and sign, increasing distinct factors, exponents, and primality of each p independently by division by every 2 and odd d with d²<=p (or verified sieve using full range), not engine strategy self-report. Complete iff no unresolved cofactor; if budget stops, return certified factors plus remaining integer residual if affordable to verify; otherwise resource refusal. Prime proofs may be recomputed deterministically with bounded work, no claim arbitrary-precision practical factoring. At most 500000 odd divisor trials for a <=10^12 prime, plus <=40 successful divisions; explicit cumulative work cap from ctx may refuse earlier. Avoid d² overflow by Integer exact arithmetic; no float sqrt. For future Pollard rho/ECM and primality certificates separate tasks; no dependency addition.

Keys: −360=−1*2³*3²*5; 999983 prime (public key requires independent trial proof before admission); 1000000000000=2^12*5^12; 49=7²; 1 empty, −1 sign−, 0 invalid. Composite pseudoprime 561=3*11*17; 10403=101*103. Reject claimed prime 49, missing exponent, zero cofactor, factor outside range, forged complete with residual, duplicate primes, tiny work cap. Product of factorizations agrees when within bounds; preserve original exact gcd/lcm APIs.

## Proposed owned paths
- crates/kernel/src/integer_factorization.rs
- crates/kernel/tests/integer_factorization.rs
- crates/kernel/src/lib.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
