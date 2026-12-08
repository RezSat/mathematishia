# MAT-EDU-0901 — Verified arithmetic, probability and finance derivation templates

v1 | specification_drafted | education | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ARI-0301, MAT-STA-0301, MAT-APP-0301, MAT-EDU-0301. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-046.

## Mathematical contract and implementation algorithm
Typed checked steps for rational addition/multiplication (common denominator using lcm, reduce by gcd), percent/proportion cross multiplication only nonzero denominator, conditional probability event intersection/conditioning positive, Bayes partition denominator, annuity/loan recurrence and timing. Each rule has source datum IDs, exact intermediate Q, assumptions and relation to final verified result; independent verifier recomputes arithmetic not prose. Student error diagnostic e.g. adding denominators, dividing by zero, confusing P(A|B) and P(B|A), interest period mismatch, only if exact witness. Hint exposes next applicable rule not answer. Scope finite rational cases, ≤64 steps, exact bits. No unverified financial/statistical advice.

## Derived acceptance keys and adversarial tests
1/2+1/3=5/6 via common6; 20% of80=16; prior1/10 likelihood.9 vs.2 posterior1/3; loan P100,i0,n4 payment25. Reject denominators added, Bayes denominator omitted, monthly/annual timing silently mixed.

## Source and proposed exclusive ownership
Existing checked teaching infrastructure and exact applied kernels.
- crates/kernel/src/applied_teaching.rs (proposed path)
- crates/kernel/tests/applied_teaching_mat_edu_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
