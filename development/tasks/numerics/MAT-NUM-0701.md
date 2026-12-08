# MAT-NUM-0701 — Significant-bit dyadic floating point reference arithmetic

v1 | specification_drafted | numerics | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0302, MAT-ARI-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Define finite BigDyadic {sign, m: unsigned Integer, e:i32}, canonical zero, otherwise m odd and value sign*m*2^e. Precision p means mantissa at most p significant bits AFTER rounding, not fixed absolute grid. Define rounding mode Down/Up/NearestTiesEven; use exact Rational reference to compute e=floor(log2(|x|))−p+1 by bit-length estimate plus exact comparisons (no f64), scale x/2^e, quotient/remainder with positive denominator. For down/up signed Euclidean rounding; nearest compare 2*r to denominator, ties choose even quotient. If rounded magnitude crosses 2^p normalize by shifting; exact zero separate. Verify signed rounding inequalities and adjacent representable grid for requested binade, including carry across powers of 2. For add/sub/mul/div compute exact rational then round (reference backend, not yet efficient production arbitrary-precision float); division zero explicit. Restrict exponent abs<=4096, precision1..1024, scalar bits cap before shifts; reject under/overflow rather than saturation. Provide outward-rounded interval ops using separate Down/Up; interval input exact or uncertainty explicit. Proof error ≤1 ulp directed, ≤1/2 ulp nearest on chosen grid. Performance task later may avoid full rational intermediate using guard/sticky bits but must match reference bit-for-bit.

## Derived acceptance keys and adversarial tests
p=3, x=9/8 at grid1/4: nearest1 (tie even mantissa4), up5/4, down1. x=15/8 tie nearest2 (mantissa8 even then normalize), x=−9/8 down−5/4, up−1, nearest−1. 1/3 p3 down5/16, up3/8 (grid1/16); exact 1/2 same all. Check cancellation and huge exponent refusal, wrong ties at binade edge; verify exact arithmetic oracle.

## Source and ownership
Integer/Rational and EvaluationContext::check_rational; existing dyadic interval grid task.
- crates/kernel/src/binary_float.rs (proposed path)
- crates/kernel/tests/binary_float_mat_num_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
