# Mathematishia execution ledger

## T00 baseline audit

- Verified baseline on 2026-12-05: `main` at `17aed1b74e0b92b0a9fd0f935924719143800cda`, working checkout clean, zero open pull requests at intake.
- [Main CI run](https://github.com/RezSat/mathematishia/actions/runs/47099128065) succeeded on the exact commit with all seven jobs. The Rust jobs run format, check, Clippy and all-feature tests with the locked workspace. Python jobs cover four wheel configurations and one source distribution rebuild. GitHub returned job conclusions and denied access to the raw log archive.
- Earlier onboarding evidence on that same commit recorded 965 Rust and 100 Python passes on Linux, a built and installed wheel, and the public CLI returning `expression: 5/6` for `expr '1/2+1/3'`. Current execution uses GitHub CI.
- Existing public and held-out corpora, teaching traces and schema-v2 solution routes are starting coverage. Their test counts do not establish independent release coverage or parity.
- Reconciled issues #6, #41, #145, and #147–#158. Every pre-existing remote branch tip except the retired dispatcher branch is an ancestor of or equals the baseline. The retired branch has three unmerged dispatcher commits and closed, unmerged PR #146. The old #147 and #155 branches equal baseline. The attachments identify the scheduler as retired. Preserve the historical registry.
- GitHub's `main` rules require pull requests and all seven exact-head checks. Issue #6 additionally requires mathematical review. The coordinator uses distinct work branches and requests approval through the PR workflow.

## Attached specifications

The master plan and DAG agree on all 68 task IDs, issue mappings, and ordered dependencies. The DAG is acyclic. Track implementation status here by task ID and retain both source documents as the roadmap. User instruction for CI supersedes the plan's local test-run step.

| Source | SHA-256 |
| --- | --- |
| Mathematishia_Master_Execution_Plan.md | `6dd44f5a1cdfe81b4fc9c0ac40c734156d1d8fe4f2a62469babf6d1a47892603` |
| Mathematishia_Task_DAG.json | `481bfb4c0802c66e976b8a8f2016264d0f0fab195c8b59dd66a7438d99938586` |

## Dependency queue

T00 baseline audit is verified. All other tasks inherit the master plan and DAG acceptance criteria. A slice contributes evidence to its parent; the parent unlocks dependents only after all parent acceptance criteria are integrated and verified.

| Task / issue | Prerequisite | State | Proposed remote branch | Exclusive paths |
| --- | --- | --- | --- | --- |
| T02.1 / #158 | T00 | Implementing | `work/benchmark-158` | `crates/cli/tests/school_routed.rs`, new T02 fixtures in `tests/problem_corpus/` and `tests/independent_qa/` |
| T04.1 / #156 | T00 | Implementing | `work/parser-156` | `crates/frontend/src/natural.rs`, `crates/frontend/tests/continuous_student_input.rs` |
| T11.1 / #151 | T00 | Implementing | `work/limits-151` | `crates/kernel/src/limits.rs`, issue #151 test files |
| T13.1 / #153 | T00 | Implementing | `work/sequence-153` | `crates/kernel/src/polynomial.rs`, `crates/kernel/tests/continuous_sequences.rs` |
| T14.1 / #154 | T00 | Implementing | `work/vector-154` | `crates/kernel/src/exact_matrix.rs`, `crates/kernel/tests/continuous_vectors.rs` |

All current task worktrees started from the T00 SHA. Shared exports, command adapters, and schema changes remain coordinator-owned. Next eligible unclaimed parents: T01, T03, T05, T08, T09, T10, T12 and T16. T07 retains its T01 dependency even though its GitHub issue has no scheduler prerequisite. T06 depends on T03 and T05.

For each increment, record base and reviewed head SHA, PR, CI run, independent review findings, merge SHA, main CI, and unfulfilled parent obligations. Resume by fetching `main`, listing open PRs and work branches, and reconciling the ledger against the exact heads before assigning the next slice.
