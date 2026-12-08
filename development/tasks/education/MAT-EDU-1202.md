# MAT-EDU-1202 — Verified derivative, limit and integration method comparison traces

v1 | specification_drafted | education | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-EDU-0302, MAT-CAL-0303, MAT-CAL-0402, MAT-CAL-0803. Owner assigns execution. Extended scope X-129.

## Mathematical contract and implementation algorithm
Project actual checked proof records into typed teaching steps (rule ID, source span/operand, before/after mathematical claim, conditions, subproof). Product/chain/quotient derivative rules; integration substitution records u=g(x),du=g' dx, transformed integral identity and back substitution; parts records chosen u,dv,v,du and residual; partial fractions exact recomposition; compare two supported primitives by derivative equality on common connected source interval (constants may differ), not expression text. Limit trace requires actual one-sided/series/rational certificate, no heuristic cancellation of undefined point; L'Hôpital only reviewed hypotheses. Method selection cost based on available verified traces, never fabricate alternate method. Cap128 steps, proof nodes, explicit trace partial.

## Derived acceptance keys and adversarial cases
∫2x cos(x²) dx=sin(x²), substitution u=x²; ∫x e^x via parts=(x−1)e^x; derivative x² sin x product; sin x/x limit1 not value at0. Reject missing du factor or global equality of primitives across pole.

## Public operation
education.calculus_methods (R): problem:E,kind:derivative|limit|integral,methods:[S] optional,max_steps:N -> verified_result,methods_and_checked_steps,trace_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/calculus_teaching.rs (proposed)
- crates/kernel/tests/calculus_teaching_edu_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
