# MAT-SER-0901 — Exact discrete Fourier transform and certified radix-two FFT

v1 | specification_drafted | series | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0301, MAT-NUM-0303, MAT-NUM-0201. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-032.

## Mathematical contract and implementation algorithm
Define DFT_N x_k=Σ_{j=0}^{N−1} x_j exp(−2π i jk/N), inverse 1/N conjugate-sign transform. For N=1,2,4 twiddles Gaussian rationals exact; general power-of-two N≤1024 use interval enclosures of twiddles with π/trig certificates and complex interval multiplication, no f64 guessed exact. Recursive radix2: split even/odd, E,O length N/2, X_k=E_k+w_N^k O_k, X_(k+N/2)=E_k−w_N^k O_k. Verify stage input partition, twiddle enclosure and butterflies; inverse scaling N, energy identity independent test exact N≤4 or interval containment. Refine twiddle precision to meet requested output width, max16 attempts, work O(N log N) complex ops and bounded bits. No arbitrary-length FFT or aliasing hidden; convolution zero-pad length≥n+m−1, circular vs linear explicit.

## Derived acceptance keys and adversarial tests
N4 x=(1,0,0,0) all1; x=(1,1,1,1) (4,0,0,0); x=(0,1,0,0) (1,−i,−1,i); inverse recovers exact input. N8 interval inverse contains original. Reject wrong sign, missing 1/N and linear convolution without padding.

## Source and proposed exclusive ownership
Transform research ALG-065; discrete numerical transform additional scope.
- crates/kernel/src/fft.rs (proposed path)
- crates/kernel/tests/fft_mat_ser_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
