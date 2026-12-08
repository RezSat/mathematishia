# MAT-ALG-0907 — Certified modular NTT convolution and CRT reconstruction

v1 | specification_drafted | algebra | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0301, MAT-NTH-0101, MAT-NTH-0202. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-033.

## Mathematical contract and implementation algorithm
For integer coefficient vectors A,B length≤512, N power2≥lenA+lenB−1. Choose verified primes p with N|(p−1), witness ω exact order N: ω^N=1 and ω^(N/2)≠1 for N>1. Radix2 NTT butterflies modp, inverse ω^-1 and N^-1. Verify transform identity via stage certificates or direct small reference. Pointwise product and inverse gives cyclic convolution; zero padding prevents wrap. Bound each integer coefficient |c_k|≤min(lenA,lenB)*max|A|*max|B| =C, combine distinct prime residues CRT until modulus M>2C, centered reconstruction unique. Verify bounds, primality, root order, modular recomposition; independent coefficient samples not sole certificate, replay all transforms or exact polynomial multiplication reference for small. If not enough primes/caps fallback existing exact multiplication, no approximate coefficient. Rational polynomial convolution via denominator clearing separate, scalar growth checked. N≤1024, prime bits existing cap, ≤16 primes, exact work.

## Derived acceptance keys and adversarial tests
A=(1,2),B=(3,4) ->(3,10,8), N4,p17,ω4 order4; negative coeff A=(1,−1),B=(1,1)->(1,0,−1), centered CRT. Reject ω=1 for N4, M≤2C, insufficient padding.

## Source and proposed exclusive ownership
RationalPolynomial multiply existing; optional performance path only after benchmark, not replacing native exact kernel.
- crates/kernel/src/ntt_convolution.rs (proposed path)
- crates/kernel/tests/ntt_convolution_mat_alg_0907.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
