# MAT-ALG-1001 — Bounded finite-extension field factorization by distinct and equal degrees

v1 | specification_drafted | algebra | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0501, MAT-ALG-0904. Owner manages implementation. Extended scope X-052.

## Mathematical contract and implementation algorithm
Square-free monic input over verified F_q. Distinct degrees: h=x mod f; for j=1 while 2j≤deg remaining, h←h^q mod remaining, g=gcd(remaining,h−x); extract degree-j block, reduce h modulo residual. Stop residual is at most one irreducible factor by degree count, verify Rabin independently. Equal degree j: for odd q try a, gcd(a,g) then gcd(g,a^((q^j−1)/2)−1); for q=2^d trace Σ_{i=0}^{dj−1}a^(2^i) and gcd(trace,g). Proper splits recurse; deterministic bounded candidate enumeration, not promised success. Verify each final factor irreducible by q-Frobenius Rabin tests and product with multiplicities. Cap q256,degree16,candidates4096, exponent preflight. Unresolved cofactor distinct from irreducible.

## Derived acceptance keys and adversarial tests
F4 α²=α+1, x²+x+1=(x+α)(x+α²); F2 x⁴+x²+1=(x²+x+1)². Reject incomplete product, wrong Frobenius, missing multiplicity.

## Proposed public route
finite_field.factor_extension (finite): field:FiniteFieldSpec,polynomial:FieldPoly -> unit,factors,multiplicities,irreducibility_certificates,unresolved_cofactor optional. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/extension_factorization.rs (proposed)
- crates/kernel/tests/extension_factorization_alg_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
