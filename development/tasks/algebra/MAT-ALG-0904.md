# MAT-ALG-0904 — Characteristic-p square-free factorization over finite extensions

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0501, MAT-ALG-0101. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-028.

## Mathematical contract and implementation algorithm
Over verified F_q, q=p^d, monic f!=0. Compute derivative. If f'=0 all nonzero exponents multiples p; pth root polynomial g has exponent i/p and coefficient a^(p^(d−1)) (inverse Frobenius since (a^(p^(d−1)))^p=a^q=a). Recursively square-free decompose g, multiply multiplicities by p. Otherwise c=gcd(f,f'),w=f/c,i=1; while w!=1: y=gcd(w,c),z=w/y; emit nonconstant z multiplicity i; w=y,c=c/y,i++; after loop remaining c is pth power, recurse as above. Verify each factor square-free gcd derivative1, pairwise coprime, exact product with multiplicities, scalar normalization. Characteristic p derivative coefficient k modp; no division by p. Extension field DDF uses q-power, but EDF over q even separate; this task only square-free stage. Degree≤16,d≤8,p within existing cap; exponent p^(d−1) preflight and repeated Frobenius d−1 times to avoid enormous integer. Recursion decreases degree.

## Derived acceptance keys and adversarial tests
F3 f=x^6+2x³+1=(x+1)^6, derivative0, pth root x²+2x+1, multiplicity6. F4 with α²=α+1, polynomial x²+α, derivative0, root x+α² since (α²)²=α. Reject treating extension coefficient pth root identity, wrong multiplicity.

## Source and proposed exclusive ownership
Finite field source derivative/pow_mod and extension arithmetic; avoid duplicating existing prime-field case.
- crates/kernel/src/finite_extension_sqfree.rs (proposed path)
- crates/kernel/tests/finite_extension_sqfree_mat_alg_0904.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
