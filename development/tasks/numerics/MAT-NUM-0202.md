# MAT-NUM-0202 — Certified natural logarithm near one via atanh series

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 80; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0001, MAT-NUM-0101. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Scope exact rational x in [1/2,2], real natural log, requested rational positive width. x<=0 undefined, positive outside interval unsupported (future range reduction), x=1 exact zero. Set z=(x−1)/(x+1), |z|<=1/3. ln x=2 atanh z=2 Σ_{k=0}^{∞} z^(2k+1)/(2k+1), derived by integrating 2/(1−z²) from0 to z. For first N terms k0..N−1, absolute remainder <= B=2 |z|^(2N+1)/((2N+1)(1−z²)), since all later denominators >=2N+1 and geometric ratio z². Tail sign equals sign z; interval [S,S+B] if z>0, [S−B,S] if z<0, [0,0] at z0. Increment exact terms with powers recurrence, N<=256; verify domain, rational sum, tail bound, exact width target. Return resource refusal if cap and cannot achieve width; no estimated precision. For future scaling x=2^k*y need log2 certified and sign-aware interval multiplication, not here. Budget scalar/intermediate bits and cumulative work, no huge power allocation.

Keys: x=2, z=1/3,N=1, S=2/3, B=2/(27*3*(8/9))=1/36; interval [2/3,25/36]. x=1/2 =>[−25/36,−2/3]. x=3/2, z=1/5,N=1, S=2/5,B=1/180? compute 2/(125*3*(24/25))=1/180 exactly; interval [2/5,73/180]. x=1 zero. Reject x=0/negative, x=3 outside scope, forged tail too small, wrong sign, zero tolerance, huge numerator/denominator, resource cap. ln(1/x)=−ln x when both admitted; nested intervals as N increases. No complex log/branch claims.

## Proposed owned paths
- crates/kernel/src/certified_constants.rs
- crates/kernel/tests/log_enclosure.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
