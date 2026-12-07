# MAT-CAL-0001 — Specify rational integration beyond certified order-two repeated pole

**Review-gated research task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 83, complexity expert, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-ALG-0001, MAT-SEM-0001, MAT-AUD-0001. Ownership development/algorithms/rational-integration. Research: ALG-055, ALG-056. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Inspect elementary_integration/partial_fractions.rs and public wire; research ALG-055/056/057/058. Existing two simple poles and repeated order-two route stay intact. Reconcile MAT-CAL-0101–0103; plan separate general Hermite, log-part certificates and bounded strategy dispatch only after representation review.

## Acceptance and failure cases
Check 1/(x-1)^3 integrates to -1/(2(x-1)^2) on each component, derivative exact with x≠1; 1/(x²+1) integrates to atan(x) over R, verify branch/domain; avoid replacing logs/atan for arbitrary irreducibles without approved representation. Require exact reconstruction, derivative and original guards; distinguish unsupported from mathematical nonintegrability.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
