# MAT-OPS-0002 — Implement deterministic dispatcher after lease design approval

**Review-gated implementation task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 90, complexity large, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-OPS-0001, MAT-VER-0001. Ownership development/dispatcher. Research: A-006, A-008, A-010. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Review the prototype development/dispatcher before deployment. Python standard-library SQLite control plane only, native Rust mathematics. Audit transactions, generation fencing, claims/expiry/recovery, protected paths, Git worktree/branch creation, CLI and trusted sandbox runner contract. Distinguish implemented prototypes from approved production controls.

## Acceptance and failure cases
Run unittest discovery, registry validation and dry-run on pinned integrated checkout. Verify 20 same-task contention gives one claim; 20 disjoint claims and 12 cap, stale token rejection and transactional rollback. Verify trusted integration adapter; address unresolved runner/authenticated remote endpoint, atomic integration, migration and archive. No real work until prerequisites and reviewer sign off.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
