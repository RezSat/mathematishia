# MAT-REL-0009 — Harden release provenance, supply chain and reproducibility

Status specification_drafted; specification v1; issue #187 and focused release PR #188. Priority 89, complexity large, high-risk release boundary. Prerequisites: MAT-REL-0002. Owned paths: scripts/release/provenance.py, docs/release/provenance.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Pin all release actions by reviewed immutable SHAs, toolchain/maturin and build tool constraints; evaluate container digest pinning, dependency license notices, artifact contents/secret exclusion, SBOM, build provenance and optional signing/attestation with free approved tooling. Lockfile is not reproducibility proof; measure two independent clean builds, document nondeterminism and platform baselines.

## Independent acceptance and rejection cases
Reject untrusted/changed action, unexpected archive content, hash mismatch, duplicate platform or corrupted provenance. Produce dependency manifest, source SHA/toolchain/build params, all artifact digests and real repeated-build evidence. Ensure PyPI OIDC job does not run untrusted project code; no keys in repo. Require review and secure failure recovery.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
