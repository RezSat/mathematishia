# MAT-REL-0002 — Qualify and integrate cross-platform release candidate pipeline

Status verification_pending; specification v1; issue #187 and focused release PR #188. Priority 99, complexity large, high-risk release boundary. Prerequisites: none beyond verified live baseline and review. Owned paths: .github/workflows/release.yml, scripts/release, crates/cli/src/lib.rs, docs/release/pypi.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
PR #188 has the prototype. Independently inspect tag guard, version guard, release-only privileges, immutable assets, artifact collision rejection and architecture/ABI tags. Review actual main before integrating. Run native build/CLI archive smoke, same wheel installed under CPython 3.10/3.11/3.12/3.13 on Linux x86_64 and AArch64, macOS Intel and Apple Silicon, Windows x64; rebuild source tarball; verify hashes and strict package metadata.

## Independent acceptance and rejection cases
Reject v0.2.0 with 0.1.0 metadata; reject divergent Cargo.lock, missing notes, unexpected target, wrong ABI, missing wheel, duplicate artifact, tag outside main, lightweight tag and unauthorized branch publishing. Require 5 CLI archives, 5 ABI3 wheels, 1 sdist, all expected jobs and independent review of exact-head diff. Record real run URLs and merge/postmerge status. Do not claim complete while any required target fails.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
