# MAT-REL-0006 — Verify public installation, hashes and version identity after release

Status blocked; specification v1; issue #187 and focused release PR #188. Priority 95, complexity large, high-risk release boundary. Prerequisites: MAT-REL-0005. Owned paths: docs/release/evidence/public-install-0.1.0.md. Paths not yet present are planned, not verified existing. Research 25_RELEASE_AND_DISTRIBUTION.md and 35_ENGINEERING_AND_ACCEPTANCE.md. Read current owner scope; worker orchestration excluded.

## Objective and implementation
Download actual published GitHub assets and PyPI distributions without rebuilding. Compare each digest to approved build and run independent installed CLI/Python checks on claimed matrix. Use real public indexes, isolated environments outside source checkout and --only-binary for wheel tests; test --no-binary separately with Rust toolchain for sdist. Verify native linkage, package metadata, license and exact version.

## Independent acceptance and rejection cases
Check --version exact, expr 1/2+1/3 => expression: 5/6, invalid command exit 2, Python expression => 5/6, linear solve => Fraction(3), checked rational restriction and quadratic roots with typed exact values. Compare documented CLI/Python parity, installed package tests and hash for each file. Record exact platforms and runtime versions, failed/missing evidence; release remains unqualified until all supported slices pass. If defect, yank when appropriate and cut patch; never modify original.

## Completion evidence
Record exact current source SHA, relevant implementation paths, approved scope, reviewed PR, actual commands/results and exact-head CI URLs, independent acceptance and post-integration evidence; identify any inapplicable check with justification. Mathematical algorithm derivation is not applicable to release infrastructure, but exact arithmetic, domain, proof and refusal regression checks are mandatory for packaged engine claims. No automatic main write, tag creation, credential access or production publication by ordinary workers. No completed status from proposal alone.
