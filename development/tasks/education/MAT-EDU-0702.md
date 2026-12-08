# MAT-EDU-0702 — Checked polynomial division, factorization and radical teaching records

v1 | specification_drafted | education | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0211, MAT-ARI-0301, MAT-EDU-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Polynomial long division Q[x]: each step state dividend residual R_i, leading quotient monomial t=LT(R)/LT(D), next R−tD, degree strictly decreases until remainder degree<degD. Replay exact identity and source guards; factorization teaching for rational roots synthetic division only where actual root witness and quotient checked, modular factorization result may display verified factor/product without fabricated elementary derivation. Radical simplification sqrt(a² b)=|a|sqrt b real b>=0, exact integer square extraction via verified factorization or bounded native radical operation, proof coefficient nonnegative and squared identity. Hints choose leading term or square factor from actual proof. Cap32 division steps, trace128.

## Derived acceptance keys and adversarial tests
(x²−1)/(x−1)=x+1 with original x≠1; divide x²+1 by x−1 ->q=x+1,r=2; sqrt72=6sqrt2; sqrt(x²)=|x| not x unconditionally. Reject incorrect remainder, dropped restriction, claimed factoring step not in certificate.

## Source and ownership
poly_division.rs, rational_factorization.rs, analytic_semantics.rs, proof_graph.rs; use existing kernels.
- crates/kernel/src/algebra_teaching.rs (proposed path)
- crates/kernel/tests/algebra_teaching_mat_edu_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
