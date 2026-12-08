# MAT-NUM-0801 — Certified Lambert W real branches and exponential-linear equations

v1 | specification_drafted | numerics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0301, MAT-NUM-0502, MAT-SOL-0402. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-012.

## Mathematical contract and implementation algorithm
Define W(z) as real roots w e^w=z. f'(w)=e^w(1+w): increasing on[-1,∞), decreasing on(-∞,-1], range minimum −1/e. Principal W0 on z≥−1/e, W_-1 on [-1/e,0) with finite branch at −1/e shared, tends −∞ as z→0−; z0 W0=0 only finite. Input exact rational z, compare against certified −1/e enclosure, equality only if exact symbolic input recognized (rational cannot equal transcendental boundary, but proof/review or refine; if unknown return conditional). For z>0 bracket [0,max(1,z)] since w e^w≥w for w≥0; for z<0 principal [-1,0]; lower branch find L by doubling negative magnitude until f(L)>z (f→0−), right−1 f≤z. Bisection with certified exp and sign, monotonicity ensures unique per branch, refine if overlap; max128 splits/32 expansions, width explicit. Symbolic equation x e^(a x)=b,a!=0 yields x=W(a b)/a, enumerate branches by real z; more general (p x+q)e^(r x+s)=c transform u=r(x+q/p), u e^u=(r c/p)e^(-s+r q/p) with nonzero p,r, symbolic comparisons may conditional. No complex W branches, no equality by tolerance.

## Derived acceptance keys, adversarial and boundary cases
W0(0)=0; W0(e)=1 if symbolic exact known; z=−1/4 two roots, one (−1,0), other <−1; z=−1 empty real. x e^x=0 only x0. Reject W_-1(0) finite, missed second root, branch equality at −1/e guessed.

## Source and exclusive proposed ownership
Uses certified monotone evaluation; DLMF Lambert W branch theorem primary review needed.
- crates/kernel/src/lambert_w.rs (proposed path)
- crates/kernel/tests/lambert_w_mat_num_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-038: [root finding and certified uniqueness](../../research/17_NUMERICAL_METHODS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Reference verification addendum
External reference check: NIST DLMF §4.13, equation 4.13.1 and real-branch description, https://dlmf.nist.gov/4.13, opened in this session. Real branch ranges agree; independent numerical proof review remains.
