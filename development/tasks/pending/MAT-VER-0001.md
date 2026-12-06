# MAT-VER-0001 — Review independent acceptance and integration authority

**Review-gated architecture task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 97, complexity expert, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-OPS-0001, MAT-AUD-0001. Ownership development/contracts/acceptance.md. Research: A-009, A-010. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Review acceptance.md and verification/ACCEPTANCE.md. Establish distinct trusted fixture custodian, reviewer and integration authority; require digest of reviewed spec, exact head/base/paths, independent acceptance, real CI and post-merge proof. Review live ruleset 27368047.

## Acceptance and failure cases
Adversarial trials: fake worker self-review, stale approval, altered fixture key, forged head, missing/failed CI job, stale base, duplicate completion, post-merge failure. All must fail closed. No reviewer identity invented; archive evidence and verify real authority.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
