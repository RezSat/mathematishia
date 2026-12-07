# MAT-NTH-0201 — Checked Euclidean integer quotient and Bézout certificate

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 93; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Existing Integer has arbitrary precision, gcd/lcm, divide_exact and modulo_positive; ordinary division intentionally absent. Polynomial extended_gcd is Q[x], not integer. Add explicitly named Integer::div_rem_euclidean(&self, divisor:&Integer)->Option<(Integer,Integer)> (never implicit /). For divisor d!=0, m=|d|, r=self.modulo_positive(m), q=(self−r).divide_exact(d). Then a=dq+r, 0<=r<|d| unique; d=0 None. Can use existing BigInt div_rem within mathema, but no narrowing. Kernel checked integer_extended_gcd(ctx,a,b) -> result {g,u,v,divisions}. If both zero canonical g=u=v=0. Else operate on A=|a|, B=|b|; initialize r0=A,r1=B,u0=1,u1=0,v0=0,v1=1. While r1!=0, divrem r0=q r1+r2; update (r0,r1)=(r1,r2), same pairs for u,v with second=u0−q u1 etc. Invariant r_i=A u_i+B v_i; remainder nonnegative decreasing; termination Euclid. Restore signs u=u0 sign(a), v=v0 sign(b), sign(0)=0. Verify g>=0, g=0 iff both zero, g divides both for g>0, au+bv=g; these alone prove gcd because every common divisor divides linear combination. If exposing teaching Euclidean trace also verify all division identities/decreasing remainders and final g; no fabricated trace. Limit input bits min(ctx.max_scalar_bits,4096), intermediate bit cap and work units; max 2*(max input bit length+1) divisions (two steps at least halve positive remainder), check each multiplication/subtraction before allocation, no machine narrowing. Existing gcd/lcm remain unchanged. No cryptographic constant-time guarantee.

Keys: −13 divrem 5 => (−3,2); −13 divrem −5 => (3,2); 13 divrem −5 => (−2,3); 0 divrem −5 =>(0,0). gcd(240,46)=2 with u=−9,v=47 (−2160+2162=2); gcd(−12,18)=6 with u=1,v=1; gcd(0,−7)=7 with v=−1; gcd(0,0)=0. Nonunique Bezout witness valid if identities hold; do not force arbitrary coefficients as sole mathematical key. Forged negative g, common divisor not gcd (e.g. g=1 for 6,9 cannot have valid Bezout), invalid remainder, wrong trace, zero division, huge bits, cap refusal. Sign and swap metamorphisms.

## Proposed owned paths
- crates/mathema/src/number/integer.rs
- crates/kernel/src/integer_congruence.rs
- crates/kernel/tests/integer_bezout.rs
- crates/kernel/src/lib.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
