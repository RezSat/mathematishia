# MAT-REL-0003 — Qualify publishing authority, protected tags and PyPI name

Status blocked; specification v1; issue #187 and focused release PR #188. Priority 98, complexity medium, high-risk release boundary. Prerequisites: none beyond verified live baseline and review. Owned paths: docs/release/publisher-evidence.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Owner-controlled task, not a worker credential task. Verify GitHub release/tag history and PyPI project name availability or ownership. Configure protected v* tag rules and protected pypi and github-release environments; restrict publishing refs; configure OIDC Trusted Publisher owner RezSat, repository mathematishia, release.yml, environment pypi. Do not expose tokens or change protections without owner's approval.

## Independent acceptance and rejection cases
Document actual environment/tag restrictions and publisher setup without secrets; unauthorized tag, non-tag run and unapproved deployment must be unable to publish. Pending PyPI publisher does not reserve a name. If project unavailable or policy cannot be enforced, block publication; do not silently change package name. Confirm release/namespace ownership.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
