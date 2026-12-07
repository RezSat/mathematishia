# MAT-NUM-0001 — Review certified numerical precision and enclosure contract

**Review-gated architecture task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 94, complexity expert, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-SEM-0001, MAT-ALG-0001. Ownership development/contracts/numerical.md. Research: A-005, ALG-059. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Decide enclosure precision, exact rational bounds versus directed rounding, endpoint convention, domain cuts and failure. Read research 17/33; reconcile current context and public outcome contract. No backend adoption before license/portability review.

## Acceptance and failure cases
Require intervals contain 1/3 and sqrt(2), [1,2]*[-3,4]=[-6,8], division by interval containing zero rejected/split only by approved policy, distinguish existence/uniqueness proof from approximate root. Test budget, outward rounding and precision refinements against independent exact keys; proposed rational bounds are not a universal floating-point policy.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
