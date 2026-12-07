# MAT-SEM-0202 — Exact finite real interval and singleton set algebra

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 87; large; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0202. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Scope finite unions of real intervals whose finite endpoints are rational or MAT-ALG-0202 selected roots, ±infinity explicit sentinels, endpoints open/closed. Infinity never included. Singleton [a,a] closed; (a,a], etc empty; reversed endpoints invalid rather than silently reorder. Empty and all-real distinguished. Exact ordering through certified compare, not Ord/Hash on algebraic witnesses. Define normalized set sorted by lower endpoints; merge overlapping intervals or touching at c if either includes c (union covers c); keep separate if both exclude c. Endpoint tie union closure OR, intersection AND. Use deterministic sweep over all distinct finite endpoints from both input sets; compare and deduplicate with certificates, partition R into open cells and singletons. For each input interval membership constant per open cell based on exact endpoint comparisons; singleton membership uses closure. Compute union OR, intersection AND, difference A AND NOT B, complement relative to R or explicit universe U (U\A). Reconstruct maximal consecutive selected cells; gap singleton excluded separates components, selected singleton bridges intervals. For membership at exact endpoint, compare with bounds and closure. Certificate binds normalized original interval lists, sorted unique endpoints and equality/order evidence, cell membership and selected truth, output reconstruction. Verifier recomputes membership from certified comparisons, no numeric samples or false exact equality. Complexity O(E²) simple deterministic insertion sort and cell scan bounded E<=64 (input interval count<=32 total), output<=65 components; cumulative algebraic compare/work cap. On unresolved order return ResourceRefusal, no arbitrary sort. General sets, integer intervals, product sets and quantified sets out of scope.

Keys: [0,1)∪(1,2] remains two intervals; [0,1]∪(1,2]=[0,2]; [0,1]∩[1,2]={1}; (0,1)∩[1,2]=empty; R\{0}=(-∞,0)∪(0,∞); [−sqrt2,sqrt2]∩[0,2]=[0,sqrt2]; relative complement [0,3]\(1,2)=[0,1]∪[2,3]. Same sqrt2 with different defining polynomial merges via exact compare. Reject closed infinity, wrong singleton closure, reversed bounds, duplicated endpoints by semantic equality, malformed witness, missing cell, cap refusal. De Morgan, commutativity, idempotence and A\A empty checked over bounded fixtures.

## Proposed owned paths
- crates/kernel/src/real_set.rs
- crates/kernel/tests/real_set_algebra.rs
- crates/kernel/src/lib.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-010: [exact rational inequality sign charts](../../research/06_EQUATION_SOLVING.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
