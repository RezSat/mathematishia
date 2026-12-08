# MAT-ALG-0906 — Exact complex selected-root addition, multiplication and inverse

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0905, MAT-ALG-0205, MAT-ADV-0301. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-029.

## Mathematical contract and implementation algorithm
Use selected roots α,β over Q(i). Sum polynomial H(z)=Res_t(f(t),g(z−t)); product H=Res_t(f(t),t^deg g*g(z/t)), handle α or β zero separately via exact test; inverse reverse polynomial z^d f(1/z), α≠0. Compute resultants over Gaussian rationals by Sylvester/interpolation field generalization, verify nonzero polynomial and square-free part. Derive rational rectangular enclosure of operation from operand boxes using complex interval arithmetic (reciprocal norm² lower>0), refine operands and enclose until result rectangle can be widened to rational boundary-nonroot box containing exactly one root of H. To ensure selection proof, enclosure must lie INSIDE count1 rectangle; candidate root existence from resultant identity and actual operand selection. Isolate H complete roots or choose test rectangle; if image point lies on candidate boundary choose alternative rational margins using finite root coordinates. Termination with separated distinct result roots and continuity, cap/refusal explicit. No arbitrary canonical complex hash. Degrees product≤8, resultant/cert limits.

## Derived acceptance keys and adversarial tests
i+i=2i, i*(−i)=1, inverse i=−i; α=√2 real,β=i sum root of (z−i)²−2 selected positive real part. α+(-α)=0 exact witness even repeated resultant; wrong conjugate rejected. Reject inverse0, enclosure not contained, unresolved root count.

## Source and proposed exclusive ownership
Generalized resultant and exact complex count/identity. This supplies guards for complex exponential families.
- crates/kernel/src/complex_algebraic_ops.rs (proposed path)
- crates/kernel/tests/complex_algebraic_ops_mat_alg_0906.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
