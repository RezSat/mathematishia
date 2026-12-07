# MAT-REL-0005 — Cut first meaningful v0.1.0 experimental baseline

Status blocked; specification v1; issue #187 and focused release PR #188. Priority 96, complexity large, high-risk release boundary. Prerequisites: MAT-REL-0002, MAT-REL-0003, MAT-REL-0004. Owned paths: docs/release/notes/0.1.0.md, CHANGELOG.md, docs/release/evidence/0.1.0.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Use existing 0.1.0 metadata, only if no tag/release/PyPI version collision; otherwise choose next unused version by reviewed decision and synchronize all manifests/lock/notes. Pin approved integrated main, read CAPABILITIES.md, verify limited claimed slices with independent positive/domain/error tests; require seven existing CI jobs and all release candidate jobs. Document actual support floor, wheel ABI, limits, known partial/unsupported outcomes, no CAS parity claim. Owner makes annotated v0.1.0 tag at exact reviewed commit and approves publishing.

## Independent acceptance and rejection cases
Tag SHA must equal reviewed base, all distribution artifacts and metadata agree; approved environments only, no skipped required check. PyPI uploads five wheels and one sdist, GitHub publishes five native archives plus package files and SHA256SUMS. GitHub labels 0.x prerelease; PyPI metadata Alpha, not PEP 440 prerelease. Verify no preexisting release or mutable overwrite; record exact public URLs only after observed success.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
