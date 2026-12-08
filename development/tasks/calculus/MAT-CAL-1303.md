# MAT-CAL-1303 — Certified definite integrals by rational parametrization of a conic radical

v1 | specification_drafted | calculus | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-1301, MAT-ALG-1101, MAT-CAL-0801. Owner assigns execution. Extended scope X-136.

## Mathematical contract and implementation algorithm
For y²=q(x) quadratic Q[x], supplied rational point (x0,y0) on nonsingular conic, parametrize line y=y0+t(x−x0). Substitute gives (x−x0)[(t²−a)(x−x0)+2y0 t−q'(x0)]=0 for leading q coeff a; nontrivial branch x=x0+[q'(x0)−2y0 t]/(t²−a), y=y0+t(x−x0). Verify exact identity and derivative dx/dt. Integrand rational R(x,y) with y=principal sqrt q: substitute to rational in t times dx/dt, preserve original source guards and y≥0. To integrate definite x interval, require supplied or certified t endpoints and monotone x(t) on connected chart, no pole or branch crossing; verify endpoint values, sign derivative, coverage by continuity. Rational integration gives primitive/evaluation or certified enclosure; indefinite chart-local expression t=(y−y0)/(x−x0) excludes x0 and may require separate chart extension. No general algebraic integrability or elliptic integrals. Caps degree≤8, chart roots≤16.

## Derived acceptance keys and adversarial cases
q=1−x² point(0,1), x=−2t/(1+t²),y=(1−t²)/(1+t²), on t∈[−1,0] x from1 to0, reversed interval correctly; ∫0^1 dx/√(1−x²)=π/2 (endpoint improper, use limit gate). q=x²+1 point(0,1), x=−2t/(t²−1). Reject spurious conic branch y<0 or chart pole.

## Public operation
calculus.conic_rationalization (R): radicand:Poly,rational_in_xy:MVRational,point:Vec,chart_interval:Interval -> rational_substitution,guarded_primitive_or_definite_value,chart_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/conic_radical_rationalization.rs (proposed)
- crates/kernel/tests/conic_radical_rationalization_cal_1303.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
