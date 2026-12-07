# MAT-ARI-0202 — Exact percentage and ratio/proportion operations with explicit conventions

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 79; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Scope exact Rational structured operations, not natural-language guess. PercentOf(p,x)=p*x/100, PercentChange(old,new)=100*(new−old)/old with old>0 (financial/general negative-base semantics explicitly excluded); ApplyChange(x,p)=x*(1+p/100) for signed rational inputs mathematical operation, no automatic clamping; ReverseChange(y,p)=y/(1+p/100) if factor nonzero, else y=0 -> all x (not unique), y!=0 -> empty. PercentPointDifference(p,q)=q−p in percentage-point units, distinct from relative change. Ratio normalize two rationals a,b as ordered primitive integer pair via denominator lcm, divide gcd(|A|,|B|), choose sign so second component positive if nonzero, otherwise first positive. (0,0) invalid ratio; a:0 nonzero valid projective pair (1:0) but quotient undefined. Proportion solve a:b=c:d with exactly one unknown via cross product ad=bc plus explicit denominators b,d!=0 (ordinary quotient proportion, not projective equality); solve one-variable linear equation with branch a=0 etc, reject extraneous denominator zero, return all admissible or empty/unique. Implement direct formulas with checked rational ops and explicit operation enums; certificate exact cross multiplication, guard and branch conditions. No guessing base value or mixing percent/ratio text, no rounding. Max scalar bits per ctx, at most 32 exact operations per request (count nested gcd/work too), check lcm/multiplication before allocation. No units in this slice; unit-aware applied task later.

Keys: 15% of80=12; change80→100=25%; apply −20% to100=80; reverse80 after −20%=100; change old0 undefined; reverse y=0,p=−100 all x, y=5 empty; 20% to25% =5 percentage points and 25% relative. ratio 1/2:3/4 =>2:3; −2:−4=>1:2; 2:0=>1:0 with undefined quotient. 2:3=x:9 ->x=6; 0:3=x:9 ->x=0; 0:b=0:2 -> all b!=0; 1:b=0:2 -> empty; 1:0 invalid for quotient proportion. Reject wrong base, wrong inverse percentage, denominator zero, both zeros ratio, rounding, overflow. Scale both ratio operands by any nonzero rational preserves normalized pair; ApplyChange and ReverseChange invert for nonzero factor.

## Proposed owned paths
- crates/kernel/src/elementary_arithmetic.rs
- crates/kernel/tests/percentage_ratio.rs
- crates/kernel/src/lib.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
