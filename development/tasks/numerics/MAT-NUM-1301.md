# MAT-NUM-1301 — Certified complex exponential, sine, cosine and principal power

v1 | specification_drafted | numerics | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0602, MAT-NUM-1101, MAT-NUM-0303, MAT-NUM-0301. Owner assigns execution. Extended scope X-140.

## Mathematical contract and implementation algorithm
For Gaussian rational point z=x+iy, exp z=e^x(cos y+i sin y). sin z=sin x cosh y+i cos x sinh y; cos z=cos x cosh y−i sin x sinh y; cosh/sinh from (e^y±e^-y)/2 with outward real intervals, cancellation tracked. tan=sin/cos only if complex denominator norm lower>0, otherwise refine or undefined if exact known zero. Principal power z^w=exp(w Log z) for z≠0, principal Arg in (−π,π], w Gaussian rational; preserve negative real point branch and boxes crossing cut uncertain. Integer exponent dispatch exact complex algebraic arithmetic, 0 exponent policy consistent; 0^w domain explicit no guessed extension. For complex box enclose real elementary monotone/trig ranges, branch-safe Log from prior task; use ball/rectangle conversion conservatively. Cap |x|,|y|≤128, refinement16, actual width.

## Derived acceptance keys and adversarial cases
exp(iπ) symbolic identity only if π exact representation, Gaussian rational exp0=1; sin(i)=i sinh1; cos(i)=cosh1; principal (−1)^(1/2)=i; real rational-power convention distinct. Reject exp identity from approximate π, branch-cut midpoint.

## Public operation
numeric.complex_elementary (C): function:exp|sin|cos|tan|power,argument:Cq,exponent:Cq optional,width:Q -> complex_enclosure,branch_and_accuracy_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/complex_elementary_full.rs (proposed)
- crates/kernel/tests/complex_elementary_full_num_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
