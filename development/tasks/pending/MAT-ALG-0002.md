# MAT-ALG-0002 — Specify remaining bounded polynomial and rational factorization gaps

**Review-gated research task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 84, complexity expert, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-ALG-0001, MAT-AUD-0001. Ownership development/algorithms/factorization. Research: ALG-006, ALG-051, ALG-052. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Review finite_field_factorization.rs and polynomial.rs at pinned base; research ALG-006/051/052. Reconcile existing divisor enumeration/square-free/factor machinery with proposed DDF and EDF MAT-ALG-0101/0102; only create new slices for missing capabilities.

## Acceptance and failure cases
F5 x^4+1=(x²+2)(x²+3) with each quadratic irreducible; F2 x³+1=(x+1)(x²+x+1). Prove multiplicity, reconstruction, irreducibility/completeness and deterministic limits. Separate rational modular lift/reconstruction from finite-field methods, preserve unresolved cases. No duplicate implementation of verified base.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
