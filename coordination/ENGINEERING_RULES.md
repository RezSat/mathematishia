# Continuous engineering contract

The authoritative queue is GitHub issues and PRs in RezSat/mathematishia;
issue #6 records durable integration checkpoints. This directory contains
development-only tooling. No runtime solver dependency or mathematical
architecture is changed by it.

## Objective

Build a general-purpose, fast, exact native Rust CAS with broad Symbolab-style
student problem coverage, genuine checked mathematical steps, adaptive
strategy selection and genuinely distinct verified alternatives. A/L is a
release milestone, not the architectural boundary. Use mathematically
generalizable shortcuts and algorithms, not canned individual answers.
External CAS software is test-oracle-only. Never trade correctness for apparent
coverage. Preserve original source restrictions before normalization. Verify
both membership and completeness where claimed; distinguish unsupported,
partial, undefined and resource outcomes. Never fabricate steps or proof.
A correct answer and a complete checked teaching trace are different claims.

## Rolling queue and ownership

The coordinator owns the queue, shared interfaces and integration. There are
up to eight breadth and four refinement execution slots. Slots are not chats.
A job has one approved issue, explicit path prefixes, dependencies, priority,
a unique branch, exact base, acceptance examples and independently keyed tests.
A worker prepares local changes; the dispatcher checks the changed paths and
runs formatting, check, strict Clippy and workspace tests before it commits,
pushes and opens a draft PR. A worker never commits, pushes, merges, closes
issues or changes CI. Shared module registration, Cargo manifests, CLI/Python
dispatch and result contracts require explicit coordinator ownership.
No direct writes to protected main, force pushes, automatic branch deletion,
or overwriting another worker's files.

Only issues authored by the authorized owner RezSat and explicitly marked
with the queue metadata format in README.md are eligible. The coordinator
checks all live work, reserves shared contracts, prioritizes nonoverlapping
ready tasks and continually replenishes the queue from measured gaps.
Unknown active branches or PRs block dispatch rather than risk collisions.
A branch claim stays reserved until its commit history is contained in
verified main and the issue is closed. Keep other work going where safe.
Do not mark an unfinished assignment completed just to free a slot.

## Review and integration

The scheduled coordinator reviews actual diffs, tests, mathematical
invariants and exact source restrictions. It integrates shared public
interfaces and reruns all seven required jobs at the exact integration
head. Preserve all reviewed histories and expected-head merge via PR;
no CI/protection bypass. Require post-merge main CI before closing
completed issues or declaring a new baseline. No worker self-approval.
If conflicts, incomplete math or failing checks exist, record the exact
blocker, preserve work and repair or defer honestly. A worker's self-report
and a successful compilation are not sufficient mathematical verification.

## Evidence and pacing

Prioritize real typed student questions, checked steps and broader native
strategies; retain independent held-out QA. Measure complete answers,
partial/refused/wrong answers, checked teaching coverage and latency
separately. Don't equate fixed internal corpora with all A/L or Symbolab.
Launch-readiness targets include at least 1,000 representative independently
keyed valid questions, at least 95% complete checked solutions in the
declared routine launch scope, at least 90% in each advertised category
and zero known wrong results/derivations in that suite. These are targets,
not current measured parity. Use local CI where available and actual hosted
CI evidence, not invented counts.

Use bounded per-run agent invocations and timeouts, explicit worker slots
and a dedicated host account. Do not create uncontrolled loops, provision
paid resources, change authentication or expand permissions automatically.
A pause stops new claims; active work is preserved. A recoverable local
journal and GitHub branch/PR records replace conversation history.

Use professional, natural-language commit messages without Conventional Commit prefixes such as feat:, fix:, docs: or chore:. Prefer concise imperative descriptions of the actual engineering change. Write idiomatic Rust with minimal necessary comments, clean abstractions, meaningful names and no boilerplate or self-referential AI language. Make focused, reviewable commits, run formatting and tests before committing, and avoid unnecessary fixup commits. Preserve mathematical correctness, independent verification and explicit domain restrictions. Do not sacrifice clarity or safety merely to make the code look human-written.
