# MAT-REL-0007 — Establish repeatable version bump, changelog and compatibility policy

Status specification_drafted; specification v1; issue #187 and focused release PR #188. Priority 90, complexity medium, high-risk release boundary. Prerequisites: none beyond verified live baseline and review. Owned paths: docs/release/version-policy.md, scripts/release/bump_version.py. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Keep all five crate versions, Cargo.lock local entries, Python version and release notes aligned. Define patch fixes, 0.x minor capability and breaking changes, 1.0 stable documented API and versioned wire schema independent of package number. Add safe version-bump helper with dry-run, clean checkout, explicit canonical X.Y.Z, monotonic version and no published tag collision; use reviewed PR, no automatic tagging/publishing.

## Independent acceptance and rejection cases
Reject duplicate/downgrade, malformed 01.2.3 or divergent manifests; dry-run leaves no diff; successful change touches only declared metadata, notes/changelog and lock entries. cargo check --locked and metadata validator pass. Document compatibility migration, corrected mathematics not preserved as erroneous behavior, release provenance and rollback/yank. No credentials or worker orchestration.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
