# MAT-SEM-0203 — Certified implication and inconsistency in univariate rational sign assumptions

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 82; large; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0201, MAT-SEM-0202. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Existing Assumptions::assess handles exact literals, premise identity/domain rank, limited nonzero products/powers; Condition variants NonZero,Positive,Real,Integer,InDomain. Do not replace or widen legacy inference. New internal method for explicitly admitted one real variable, bounded polynomial sign premises and goals (or rational with source guards). Translate Condition::NonZero and Positive into polynomial/rational sign atoms only when conversion checked; Real membership follows declared real variable and total real polynomials, Integer/other unsupported membership -> Unknown. Use MAT-SOL-0201 exact Boolean truth set with all original guards G; assume all source expressions must be defined. Let S=G AND premises. Check S empty => InconsistentPremises, never explosion/Proven. Else goal T; if S AND NOT T empty -> Entailed with counterexample-set emptiness certificate. If S AND T empty -> Refuted. Otherwise Unknown (both possible) with optional certified nonempty sets/witness. Distinguish unsupported fragment and budget from Unknown logical undecided; no unsupported atoms discarded. Guard implication separately: to prove source guard implies target definedness, include target guard as goal, not silently restrict S to target guard. For a goal expression whose definedness is not proved everywhere on S, return Conditional/Unknown or explicit counterexample; never vacuously entail based on restricted goal domain. Certificate verifies exact sets and all premise/goal binding, use existing set algebra; no numerical sample-only assertion. Limit <=16 atoms/depth16/degree8 total32 per Boolean solver, cumulative budget. No multivariate or general transcendental theorem proving.

Keys: premises x>2 entails x²−4>0 and x!=0; x²−2=0 does NOT entail x>0 (both signs), goal x²=2 entailed; x>1 AND x<0 inconsistent; x>0 entails (x²−1)/(x−1) defined? No, x=1 counterexample; x!=0 entails 1/x defined. x²+1>0 with no premises entailed on R; x<0 refutes x>0. Unsupported Integer(x) not silently dropped, wrong variable/domain, empty S mislabeled proven, omitted source guard, forged empty counterexample set, resource cap. Recheck exact implication status versus legacy Assumptions status, no change to existing public behavior.

## Proposed owned paths
- crates/kernel/src/assumptions.rs
- crates/kernel/tests/univariate_assumption_implication.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
