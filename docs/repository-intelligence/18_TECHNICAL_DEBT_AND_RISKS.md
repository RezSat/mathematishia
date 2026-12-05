# Technical debt and risks

Implementation revision: `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`. Source-backed interim audit; not a completed independent validation.

## RISK-001 — high

Raw expression construction may erase original exclusions before conversion; a strict route must preserve history before normalization.

Evidence: definedness.rs L52–172, L272–410; expr.rs L14–130; capabilities: CORE-DOMAIN, CORE-EXPR, EQ-SOURCE. Status: Static known representation boundary; no failing public route reproduced. Recommendation: Require source-bound admission, provenance mutation tests; block weakening source guards. Blocking: conditional: affected downstream claims/integration only.

## RISK-002 — high

Canonical trace replay detects alterations but shares generator logic; does not independently establish all displayed mathematical claims.

Evidence: step_records.rs L1663–1675; capabilities: TEACH-RECORDS, API-RESULT. Status: Static architectural observation; not a confirmed invalid trace. Recommendation: Separate semantic rule obligations from canonical formatting/replay; block broad complete-trace claims. Blocking: conditional: affected downstream claims/integration only.

## RISK-003 — medium

Shared classification/conversion or critical-point construction may create common-mode failure.

Evidence: solution_certificates.rs L378–461; inequalities.rs L611–727; capabilities: EQ-SOURCE, EQ-POLYNOMIAL, INEQ-RATIONAL. Status: Static inference, not a reproduced defect. Recommendation: Independently keyed root, restriction and sign interval oracles. Blocking: no general block.

## RISK-004 — high

Shared exports, evaluation context, dispatch and schema are contention points.

Evidence: CONTRIBUTING.md; issue #6; kernel lib.rs and problem_result.rs; capabilities: API-RESULT, CORE-BUDGET. Status: Documented and static. Recommendation: Single integration owner and explicit interface changes; block simultaneous overlapping changes. Blocking: conditional: affected downstream claims/integration only.

## RISK-005 — high

Deterministic work and bit caps are not process wall-clock or memory isolation.

Evidence: context.rs L37–82; budget.rs L1–148; capabilities: CORE-BUDGET. Status: Documented implementation boundary. Recommendation: Audit every allocation/search path; enforce external isolation before hostile service deployment. Blocking: conditional: affected downstream claims/integration only.

## RISK-006 — medium

A sign-change bracket is not an exhaustive root set; square-free Sturm isolation has distinct contract.

Evidence: root_isolation.rs; real_root_isolation.rs L225–355; capabilities: ROOT-BRACKET, ROOT-STURM. Status: Static documented boundary. Recommendation: Keep separate completeness tags; repeated and even-root cases; do not conflate. Blocking: no general block.

## RISK-007 — medium

Ideal certificates or irreducible factors do not imply solved roots.

Evidence: groebner.rs L577–649; polynomial_equation_dispatch.rs L161–242; capabilities: ALG-GROEBNER, EQ-POLYNOMIAL. Status: Static mathematical deduction. Recommendation: Explicit solution extraction and domain-completeness certificates before system solving claims. Blocking: no general block.

## RISK-008 — medium

Bounded exact strategies may be mistaken for universal symbolic support.

Evidence: trigonometry.rs L619–740; partial_fractions.rs L300–407; analytic_semantics.rs L1125–1205; capabilities: TRIG-PERIODIC, CALC-INT-PF, ANA-RADICAL. Status: Static source-backed bounds. Recommendation: Expose precise refusal boundaries and independent fixtures. Blocking: no general block.

## RISK-009 — medium

Legacy and unified paths differ; identical mathematical coverage or serialization cannot be presumed.

Evidence: problem_result/wire/solution.rs L1–168; CLI/Python checked_results.rs; capabilities: API-RESULT. Status: Static interface concern. Recommendation: Cross-interface differential tests keyed to explicit schema versions. Blocking: no general block.
