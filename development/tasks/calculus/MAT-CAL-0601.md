# MAT-CAL-0601 — Rational differential equation g'+a g=r for polynomial a

v1 | specification_drafted | calculus | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0403, MAT-ALG-0211, MAT-LIN-0301. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Given nonzero a(x)∈Q[x], r=N/D reduced Q(x), solve for rational g exactly or certify no rational g (not no elementary integral). At any irreducible finite pole q of g, order k>=1: g' has pole k+1 because char0 and gcd(q,q')=1; polynomial a*g has at most k. Thus pole order of r must k+1. Every r simple pole rules out rational g; g cannot have pole outside r. Let D=∏ q^m monic normalized, H=∏ q^(m−1). Then g=G/H, polynomial G; H can also be computed from gcd(D,D') with monic normalization. If r=0, g=0 unique rational solution: any nonzero rational g has leading Laurent degree k at ∞, a*g has degree k+deg a, strictly dominates g' degree k−1, contradiction. For r!=0 let d=deg N−deg D (possibly negative), e=deg a>=0. Leading degree g must d−e, so deg G=deg H+d−e. If <0, no nonzero g. Set G=Σ unknown_j x^j up to that bound. Multiply equation by D H²: D(G'H−GH'+a G H)=N H². Equate coefficients to exact linear system; solve with affine/empty proof, uniqueness follows no nonzero homogeneous rational solution. Verify original rational identity and source guards; negative conclusion from simple pole, degree impossibility or linear inconsistency witness only. Degree≤12, ansatz degree≤24, rows<=64 and exact matrix cap (split or refuse if actual solver smaller). Integrand r exp(∫a) then primitive g exp(∫a) verified. Do not promote rational-g failure to full Risch non-elementarity.

## Acceptance fixtures and failure tests

a=1,r=−1/x²+1/x ->g=1/x. a=1,r=1/x no rational g by simple pole. a=2,r=x ->g=x/2−1/4. a=x,r=x³+2x ->g=x² (g'+xg=2x+x³). a=1,r=1/x² no rational g: H=x,d=−2,e0, deg G=−1. r0 g0. Reject unreduced denominator falsely simple, a0 outside slice, wrong ansatz bound.

## Source and ownership

RationalPolynomial, extended_gcd.rs, exact_matrix.rs, rational_function.rs. Resolve MAT-CAL-0403 for this subproblem only.
- crates/kernel/src/rational_differential.rs (proposed path)
- crates/kernel/tests/rational_differential_mat_cal_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
