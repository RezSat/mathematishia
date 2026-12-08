# MAT-ALG-0901 — Complete ordered Buchberger algorithm with ideal-membership certificates

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0602, MAT-ALG-0207. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-026.

## Mathematical contract and implementation algorithm
Input nonzero ordered ring Q[x_1,..,x_n], order explicit, list original generators incl zero allowed. Normalize nonzero generators monic, keep representation vector of multipliers of original generators. Initialize queue of unordered pairs, stable priority lcm total degree then pair indices. For each pair compute S polynomial with normalized leading monomial, reduce by current ordered basis using MAT-ALG-0602, updating multiplier vector by quotient subtraction; verify f=S relation and remainder. Nonzero remainder normalized monic, add to basis and enqueue all new pairs. Zero remainder records pair proof. Each new leading monomial not divisible by previous LMs, so leading monomial ideal strictly increases; Dickson lemma implies eventual termination over finite variables, cap may interrupt. When queue empty, interreduce: remove polynomial with LM divisible by another (retain ideal representation via reduction; only remove if exact reduction to zero by retained basis or prove replacement preserving ideal), reduce each tail by others and monic normalize; recompute complete final pair reductions and both ideal inclusions. Certificate output original generator representations for each basis element, original generators reduce zero by final basis, every final S-pair reduces zero, reducedness and monicity under selected order. Unit ideal [1], zero ideal [] conventions. Optional membership target reduce by verified basis, zero iff member; nonzero normal form proof. Initial n≤4, generators≤8, terms≤512,basis≤32,pairs≤512, total steps≤8192; no cap refusal reported complete. No F5 or unproven pair criteria.

## Derived acceptance keys and adversarial tests
I=<x²−y,xy−1>, lex x>y yields reduced basis x−y²,y³−1; verify both directions. Grlex yields basis x²−y,xy−1,y²−x. I=<x,1−x> unit ideal. I=<0> empty basis. Reject omitted S pair, wrong term order, nonzero basis not in original ideal, reducedness falsely claimed.

## Source and proposed exclusive ownership
Existing groebner.rs bounded fixed lex; reuse representation verifier where compatible, preserve legacy. This is missing ordered algorithm dependency.
- crates/kernel/src/ordered_groebner.rs (proposed path)
- crates/kernel/tests/ordered_groebner_mat_alg_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
