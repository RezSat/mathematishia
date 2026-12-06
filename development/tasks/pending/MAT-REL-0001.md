# MAT-REL-0001 — Define objective release gates and capability coverage map

**Review-gated architecture task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 85, complexity medium, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001. Ownership development/releases. Research: A-004, A-009. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Review release gates in development/releases/GATES.md and 337-feature target/80-algorithm ledgers. Classify each supported slice at pinned main from exact source and public interface evidence; preserve unsupported status. Define release subset before testing.

## Acceptance and failure cases
Require independent keyed suite, zero wrong/false complete in claimed suite, all negative/budget cases, actual counts and outcome classification, exact-head seven jobs, installed artifact checks and documented limits. Benchmark competitors only comparable versions/domain/input; no unsupported parity.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
