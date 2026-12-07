# MAT-ARI-0201 — Exact recurring decimal and rational radix conversion

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 83; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Existing frontend finite decimal lowering exact, max256 digits; no change to legacy grammar. New structured typed conversion (base 2..36, sign, integer digits, finite prefix digits, optional nonempty repeating digits). No locale or auto-detect, ASCII digits 0–9,A–Z, case accepted and normalized uppercase; reject digit>=base, whitespace, empty integer part unless explicitly reviewed. For unsigned I integer, prefix P length m, repeat R length n>0, value sign*(I+P/b^m+R/[b^m(b^n−1)]); finite repeat absent omit last term. Leading zeros length significant; normalize via Rational::new. Reverse rational p/q: take absolute numerator, divrem p by positive q -> integer part; long division using remainder map r -> index before each digit. If r=0 terminate; if repeated r, prefix digits before first occurrence, cycle from first occurrence; step r*b=q*d+r', 0<=d<b, 0<=r'<q. Integer part by repeated Euclidean division by b. Canonical finite representation uses no repeating zeros/alternative trailing (b−1) representation; negative zero normalized. If cap reached before remainder zero/repeat, return explicit partial prefix and exact remaining remainder/q scaled b^−k only if reviewed result contract; default resource refusal, never silently approximate or claim finite. For verifier check formula exact rational and reverse sequence remainder transition, minimal repeating cycle via first repeated remainder, no leading zero integer except zero. Max input/output digits 256, radix<=36, cumulative powers/remainders/work, no giant allocation from denominator. Depend on integer Euclidean helper for reverse: add MAT-NTH-0201 dependency (see registry). No parser syntax extension or public routes yet.

Keys: decimal 0.(3)=1/3; 0.1(6)=1/6; 12.34(56)=61111/4950 (12 +34/100+56/9900 = 122222/9900); 0.(9)=1 canonical finite; binary 0.(01)=1/3; hex A.F=175/16; -0.(142857)=−1/7; rational 1/8 => decimal0.125 finite; 1/6 =>0.1(6); 1/97 may exceed small cycle cap and refuse. Reject invalid digit, repeat length0, wrong sign, base1/37, leading zero repeat treated as shorter, repeated remainder proof forged, 0/0, overlong digits. Round-trip exact rational and canonical reverse. Teaching trace long division typed, not prose proof.

## Proposed owned paths
- crates/kernel/src/radix_conversion.rs
- crates/kernel/tests/radix_conversion.rs
- crates/kernel/src/lib.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
