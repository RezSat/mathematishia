# MAT-OPS-0003 — Qualify concurrent claims and worker recovery

**Review-gated verification task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 89, complexity large, high risk, issue #185. Capabilities: coordinator, github-read, trusted-test-host. Prerequisites MAT-OPS-0002. Ownership development/verification. Research: A-009, A-010. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Qualify actual independent isolated host, real provider and model availability/cost; follow verification/ACCEPTANCE.md. Use a reviewed low-risk task only, not production math redesign. Run 12/20 simulated and actual capacity trials, report resource constraints.

## Acceptance and failure cases
Demonstrate actual agent process, unique worktree/branch, four cargo checks, scoped changes, independent exact-head CI and real review, merged result plus post-merge CI. Reconcile a deliberately interrupted worker and restart. No fabricated logs; stop on provider cost or quota, no paid fallback.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
