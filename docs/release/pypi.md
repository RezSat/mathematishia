# Mathematishia release engineering

## Version policy
All five Rust crate manifests, Cargo.lock workspace package entries, Python project version and release notes must agree. Use canonical X.Y.Z tags vX.Y.Z. Keep 0.x during experimental API evolution: patch for compatible fixes, minor for meaningful new mathematical capability or documented pre-1.0 incompatibility. Use 1.0 only after defined public API stability and verified maturity, not an arbitrary task count. Never move a published tag or replace published files. The first candidate is v0.1.0 because existing metadata is 0.1.0; confirm tag and PyPI availability first.

## CI/CD
Existing required CI remains untouched. release.yml builds on release-related PRs, manual dry runs, and v* tag pushes. The validate job rejects metadata/tag mismatch, absent changelog/notes and tags outside main or lightweight tags. Five native targets run full Rust checks, build and execute the archived CLI; wheel tests install the *same* built ABI3 wheel under CPython 3.10, 3.11, 3.12 and 3.13. Linux wheels use manylinux_2_28; Linux CLI is glibc 2.35+ (Ubuntu 22.04 baseline). macOS targets 11.0+ Intel and arm64; Windows x64. Source archive is rebuilt and tested. Aggregate step checks distribution metadata/count and creates SHA256SUMS. PR/manual runs never publish. Ordinary main pushes do not publish.

## Owner setup (one time, before tagging)
1. Confirm PyPI project name ownership/availability at https://pypi.org/ and TestPyPI independently if rehearsing. Pending Trusted Publisher does not reserve a name.
2. GitHub Settings > Environments: create **pypi** and **github-release**, configure available reviewer/approval controls, restrict deployment to release tags, protect v* tags from unauthorized creation/update/deletion using a tag ruleset. If these controls cannot be enforced, do not create release tags until an equivalent reviewed protection exists.
3. On PyPI, configure Trusted Publisher for project mathematishia, owner RezSat, repository mathematishia, workflow release.yml, environment pypi. No API token in repository or workflow. Configure TestPyPI separately and qualify a rehearsal through an isolated environment before production.
4. Review focused release PR and confirm successful release-candidate run and existing required CI. Merge via protected main; verify post-merge CI. Confirm no duplicate tag/version, changelog and release notes reflect exact baseline and no high-risk unresolved defect. Record independent review and selected capability checks.

## Repeatable release
On an approved clean main checkout, for a future version update all metadata and regenerate/check the lockfile, add version-specific notes and changelog through PR. Run all checks before tagging. On the exact reviewed integrated commit, an authorized maintainer executes:
```sh
git fetch origin --tags
git switch main
git pull --ff-only
git tag -a v0.1.0 -m "Mathematishia 0.1.0 — experimental baseline"
git push origin refs/tags/v0.1.0
```
Use the selected version instead of 0.1.0 for future releases. A tag push triggers the complete matrix; only a successful aggregate may enter the protected PyPI job. After PyPI success, the separately protected GitHub job publishes native archives, wheels, source distribution and hashes using that exact tag. 0.x releases are labeled GitHub prerelease; PyPI 0.1.0 is a normal distribution with Alpha classifier, not PEP 440 prerelease. Do not use a tag as a test trigger: use PR or manual build first. Do not publish on failed/absent checks.

## Verify and recover
Download each CLI archive, verify SHA256SUMS, check version, help, exact arithmetic and error behavior. Install the exact published package in fresh environments, verify metadata version, exact arithmetic, restrictions and checked records; compare downloaded artifacts to the tested hashes. Archive run links and release evidence. If PyPI succeeds but GitHub publication fails, inspect immutable PyPI files/hashes and rerun only failed GitHub job (never reupload or replace an already-published version). If any incorrect distribution escapes, document defect, yank PyPI when appropriate and cut a corrected new patch. Do not rewrite history. No package signing/notarization, musl, Windows ARM, free-threaded or non-CPython support is claimed until qualified; no paid service assumed.

References: https://docs.pypi.org/trusted-publishers/ ; https://www.maturin.rs/distribution ; https://semver.org/spec/v2.0.0.html
