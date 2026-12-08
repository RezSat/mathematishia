# MAT-CAL-0903 — Hermite reduction at normal factors of a differential tower

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0902. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-031.

## Mathematical contract and implementation algorithm
K=Q(x), tower variable t with reviewed D(t) polynomial in t degree≤1. For monic square-free q(t)∈K[t] with gcd(q,Dq)=1 (normal factor), proper term A/q^m,m≥2. Choose B modulo q from −(m−1)B Dq ≡ A modq via field EGCD. Identity D(B/q^(m−1))=(D B q−(m−1)B Dq)/q^m. Compute C=[A−D B q+(m−1)B Dq]/q exact in K[t]. Replace A/q^m by D(B/q^(m−1))+C/q^(m−1), reduce polynomial parts as needed. Termination decreasing pole order; denominator coefficient field guards preserved. If gcd(q,Dq)≠1 (special factor, e.g. t for exp), do NOT apply inversion; route special factor to separate analysis. This only reduces normal repeated poles to square-free residual in differential tower, no full integrability decision. Verify exact recomposition derivative and q normal proof, including coefficient derivatives D B. Cap degree8,m≤8, field coefficient degree16, repeated work.

## Derived acceptance keys and adversarial tests
t=e^x,D t=t, q=t−1 normal since Dq=t≡1 modq. A=1,m2, B=−1, C=[1+(-1)t]/(t−1)=−1. Thus 1/(t−1)^2=D(−1/(t−1))−1/(t−1). q=t special gcd(t,t)=t, must not invert. t=ln x, q=t,Dq=1/x unit modq, valid. Reject ordinary ∂t mistaken D and missing coefficient derivative.

## Source and proposed exclusive ownership
Generalizes existing rational Hermite reduction, no assertion entire Risch procedure.
- crates/kernel/src/differential_hermite.rs (proposed path)
- crates/kernel/tests/differential_hermite_mat_cal_0903.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
