# MAT-REL-0008 — Extend supported distribution targets and Python versions after qualification

Status research_required; specification v1; issue #187 and focused release PR #188. Priority 88, complexity expert, high-risk release boundary. Prerequisites: MAT-REL-0002. Owned paths: docs/release/platform-qualification.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Inventory Windows ARM64, musllinux x64/AArch64, older glibc, additional CPython minors (including free-threaded ABI), minimum macOS/Windows, 32-bit only if justified, other interpreters and Rust compiler floors. Use actual native runtime tests and PyPI tags; never claim every architecture just from cross-compilation. Assess cost, wheel tags, stable ABI/ABI3t, linker and legal redistribution. Split into bounded platform slices before implementation.

## Independent acceptance and rejection cases
For each admitted target validate native archive and wheel ABI compatibility, fresh install and exact result corpus, no hidden emulation or source fallback; record unsupported targets explicitly. Verify no duplicate wheel tags and enforce release matrix only for qualified targets. No paid runners/services without owner approval.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
