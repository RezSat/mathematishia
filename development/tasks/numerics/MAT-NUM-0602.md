# MAT-NUM-0602 — Certified log/sqrt branch enclosures for complex rectangular boxes

v1 | specification_drafted | numerics | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0301, MAT-TRI-0601, MAT-NUM-0301. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Admit exact Gaussian rational z=a+ib and explicit principal branch policy: Log z=ln|z|+i Arg z, z!=0, Arg∈(−π,π], negative real axis value defined but not analytic across it; sqrt z principal Re>=0, if Re=0 Im>=0, sqrt negative real +i sqrt(|a|). For exact rational point use norm²=a²+b², log real part (1/2)ln(norm²), imag atan2(b,a). sqrt: r=sqrt(norm²), u=sqrt((r+a)/2), v=sgn(b)*sqrt((r−a)/2) with b=0 special negative axis positive imag, z0 exact0. Certified intervals from outward operations, clamp tiny negative radicand lower to0 only using proven r>=|a|; refine precision until width, verify complex square and principal sign theorem. For rectangular boxes not crossing origin or negative real axis, log bound via interval norm² and atan2 quadrant splitting; if branch cut touched/crossed return explicit branch uncertainty (do not join across discontinuity); box sqrt same policy. Initial point slice required, box slice only with reviewed quadrant interval proof. Caps16 refinements, rational bits, no generic complex analytic continuation.

## Acceptance fixtures and failure tests

Log(1)=0; Log(−1)=iπ principal point; sqrt(−4)=2i; sqrt(3+4i)=2+i; sqrt(3−4i)=2−i; Log0 undefined; box spanning negative real axis cannot finite narrow argument interval by averaging. Reject wrong imaginary sign, clamping without theorem or principal log product identity.

## Source and ownership

Existing exact complex quadratic roots and Gaussian rational draft; no claim new backend exists.
- crates/kernel/src/complex_elementary.rs (proposed path)
- crates/kernel/tests/complex_elementary_mat_num_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
