# MAT-REL-0004 — Rehearse release publication in isolated TestPyPI environment

Status blocked; specification v1; issue #187 and focused release PR #188. Priority 97, complexity medium, high-risk release boundary. Prerequisites: MAT-REL-0002, MAT-REL-0003. Owned paths: .github/workflows/release-rehearsal.yml, docs/release/rehearsal-evidence.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Add separately reviewed manual-only TestPyPI rehearsal workflow with explicitly opted-in dry distribution and separate testpypi Trusted Publisher/environment, using the same verified artifact contract. Avoid changing production PyPI or GitHub releases. Use an unused TestPyPI version and document exact candidate version/commit; no arbitrary tag release. Verify actual OIDC subject, artifact identity, immutable version, import and clean install.

## Independent acceptance and rejection cases
Reject non-approved workflow/ref, wrong OIDC environment, incomplete matrix, duplicate version or artifact mismatch. Download TestPyPI artifact without falling back to production indexes; compare SHA256 with build, install with no unrelated dependencies and verify version, exact 1/2+1/3=5/6, domain/checked records. Record run and test evidence; if service/credentials unavailable, report blocker rather than fake success.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
