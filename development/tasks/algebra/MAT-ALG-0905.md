# MAT-ALG-0905 — Exact complex selected-root equality and zero testing

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0401, MAT-ADV-0301. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-029.

## Mathematical contract and implementation algorithm
Represent selected complex algebraic root as square-free monic f∈Q(i)[z], rational open rectangle with exactly one distinct root and certified boundary nonzero. For two witnesses f,g, if rectangles disjoint interiors (boundaries nonroot for each) roots distinct; if overlap, compute gcd h over Q(i)[z]. Intersection rectangle may have h root on boundary though each source box boundary excludes respective source polynomial and h divides both, hence any intersection boundary lies on one original boundary and h nonzero; count roots of h in intersection. If count1 roots equal (both source unique); count0 distinct even if boxes overlap. If rectangles overlap only boundary, distinct by source boundary nonzero. For signless test g(α)=0 use gcd(f,g) count in f rectangle (boundary safe); nonzero proof exact. Refinement split original rectangle with certified no boundary roots and select unique nonzero count child, preserve identity; no complex total order for math. Canonical minimal polynomial over Q(i) if complete factorization in that field exists; do not hash noncanonical witnesses. First slice identity/zero tests only. Degree≤8, gcd exact, rectangle count budget.

## Derived acceptance keys and adversarial tests
α=i represented by f=z²+1 upper box and g=z−i same rectangle ->equal; α=i and −i disjoint ->distinct. g=z²+1 at α=i zero, g=z+ i nonzero. Overlapping boxes containing distinct roots f=z−1,g=z−2 gcd1. Reject false equality from overlapping numeric boxes, boundary-root witness.

## Source and proposed exclusive ownership
Complex polynomial field operations require Gaussian rational coefficient Euclid; extend selected-root tasks.
- crates/kernel/src/complex_root_identity.rs (proposed path)
- crates/kernel/tests/complex_root_identity_mat_alg_0905.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
