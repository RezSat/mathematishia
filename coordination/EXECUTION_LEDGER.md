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

## Integration checkpoint

| Slice | Exact candidate | PR | Latest recorded CI | State |
| --- | --- | --- | --- | --- |
| T01.1 / #41 | `4692303ce75e56f3d6ec519bedec50f451135ef8` | [#159](https://github.com/RezSat/mathematishia/pull/159) | [7/7 passed](https://github.com/RezSat/mathematishia/actions/runs/47476904599) | Independently reviewed and merged as `0758a4d6988c491bce9c5566f7a02981742534a6`. [Integrated main CI](https://github.com/RezSat/mathematishia/actions/runs/47498832705) pending at checkpoint. Full T01 remains open. |
| T02.1 / #158 | `3417638b83b4020f116e6c2eb42728163bd28aa8` | [#167](https://github.com/RezSat/mathematishia/pull/167) | [Passed](https://github.com/RezSat/mathematishia/actions/runs/47477133322) | Independently reviewed. 19 public, 10 valid adversarial, 2 malformed. Refresh against main. |
| T04.1 / #156 | `8f7fab3a6af4045e7428b88ddf1cfa48782d0ecc` | [#161](https://github.com/RezSat/mathematishia/pull/161) | [Current-base run](https://github.com/RezSat/mathematishia/actions/runs/47498868897) | Reversed trig equality. Independent review of `9bf6844`; base refresh was clean. |
| T08.1 / #148 | `46ee74dc82a80ee1bece64d0c8704ab56c15374a` | [#165](https://github.com/RezSat/mathematishia/pull/165) | [Passed](https://github.com/RezSat/mathematishia/actions/runs/47477051286) | Grouped quartic. Independently reviewed. Refresh against main. |
| T09.1 / #149 | `a60923445781807290a5ff4e43bdca6cb13ea986` | [#164](https://github.com/RezSat/mathematishia/pull/164) | [Passed](https://github.com/RezSat/mathematishia/actions/runs/47477020907) | Rootless-cofactor sign charts. Independently reviewed. Refresh against main. |
| T10.1 / #150 | `139bf676cebf77c5805029c860fc1e3ae338d0cb` | [#166](https://github.com/RezSat/mathematishia/pull/166) | [Rerun](https://github.com/RezSat/mathematishia/actions/runs/47498916742) | Exact tangent families. Old head failed Rust test compilation due to closure lifetimes. Typed closure and refreshed against main. |
| T11.1 / #151 | `f613ad90c0557d45fef07513c4b0439c8a3e0fe0` | [#163](https://github.com/RezSat/mathematishia/pull/163) | [Passed](https://github.com/RezSat/mathematishia/actions/runs/47477077409) | Shifted analytic limits with CLI/Python tests. Addressed independent review by bounding route probe. Refresh against main. |
| T12.1 / #152 | `03e89b3ec9c793e488a65ab93b40808e41802c3c` | [#169](https://github.com/RezSat/mathematishia/pull/169) | [Pending](https://github.com/RezSat/mathematishia/actions/runs/47498974404) | Two simple rational poles on unified CLI/Python with independently keyed tests. Review exact head. |
| T13.1 / #153 | `267f842b62c0b7c251d58f7b0d07d8925d458fba` | [#160](https://github.com/RezSat/mathematishia/pull/160) | [Passed](https://github.com/RezSat/mathematishia/actions/runs/47476906932) | Independently reviewed kernel prefixes and sums. CLI/Python adapters and missing-parameter cases remain. Refresh against main. |
| T14.1 / #154 | `7d2fab5da1a4b029b98d6670575132700a76db80` | [#162](https://github.com/RezSat/mathematishia/pull/162) | [Passed](https://github.com/RezSat/mathematishia/actions/runs/47476908020) | Independently reviewed kernel inner products. Public adapters and additional vector operations remain. Refresh against main. |
| T16.1 / #6 | `905e0388c398bfb94ea491d2a7f671f16e1a2667` | [#168](https://github.com/RezSat/mathematishia/pull/168) | [Pending](https://github.com/RezSat/mathematishia/actions/runs/47498918656) | Bounded primitive-endpoint candidate enumeration. Review exact head. |

T05.1 has uncommitted work in `/workspace/math-worktrees/t05` within `step_records.rs` and new `step_records/quadratic.rs`. Inspect and finish it before reassigning those paths. T03 remains ready. No parent task beyond T00 has satisfied all acceptance requirements. No parity conclusion.

The independent-review agent reported an account usage limit during this checkpoint. Prioritize reviewing and integrating already submitted work, keep the remaining worktree reservations visible, and open additional worker slots only when usage permits. GitHub CI runs tests from pushes and PRs; do not duplicate those checks locally. Record completed CI against exact heads, refresh compatible branches one at a time against current main, and preserve genuine review requirements.

## Follow-up checkpoint

- T01.1 and T04.1 passed all seven jobs on their PR heads and integrated main commits. T04.1 merged as `5f1b873c921ac662755234d9768eb690e7b09bbc`; [its main run passed](https://github.com/RezSat/mathematishia/actions/runs/47499087849).
- T02.1 [passed its refreshed PR run](https://github.com/RezSat/mathematishia/actions/runs/47499132263) and merged as `17b82d722f3fef3824b1ca81e9b3f568bb348a5e`. [Integrated main CI](https://github.com/RezSat/mathematishia/actions/runs/47499294447) is tracked separately.
- T03.1 [#171](https://github.com/RezSat/mathematishia/pull/171), `a1abc69281a4ab9afd34cd3e8581b38e58747002), documents the checked result contract and checks stable v1/v2 exact values and resource statuses. [CI passed](https://github.com/RezSat/mathematishia/actions/runs/47499378891). Independent review and certified approximation/graph interface work remain.
- T05.1 [#170](https://github.com/RezSat/mathematishia/pull/170), `bdb6ba915b8b9b3d170b7a5d1ecef381d1981166), preserves the teaching work and adds independent completing-the-square keys, source mismatch, forged claim and budget regression tests. [CI passed](https://github.com/RezSat/mathematishia/actions/runs/47499262713). Independent review and public teaching projection remain.
- T09.1 refreshed to `ed69b9d11b5d0bc94dd5ad0fac6a846d771faba3` after T02.1. [Refreshed CI](https://github.com/RezSat/mathematishia/actions/runs/47499316353).
- T10.1 [passed its corrected CI run](https://github.com/RezSat/mathematishia/actions/runs/47498916742). Refresh against main and review the exact candidate.
- T12.1 [failed the Python wheel and source distribution jobs](https://github.com/RezSat/mathematishia/actions/runs/47498974404). The Linux Rust check passed. GitHub exposes summary status only here. Both the workflow archive and direct job log were denied after redirects, to `results-receiver.actions.githubusercontent.com` and `productionresultssa2.blob.core.windows.net` respectively. Inspect the Python job log, fix the cited failure, and rerun exact-head CI before integration. No diagnosis is confirmed yet.
- T16.1 [passed CI](https://github.com/RezSat/mathematishia/actions/runs/47498918656). Primitive endpoint enumeration and candidate caps were reviewed. Refresh against main before integration.

- T02.1 [integrated main CI passed](https://github.com/RezSat/mathematishia/actions/runs/47499294447).
- T09.1 [#164](https://github.com/RezSat/mathematishia/pull/164) merged as `a827e889d5dec6cc616c27bb3f11bc24102b91d3`; [all seven checks passed on integrated main](https://github.com/RezSat/mathematishia/actions/runs/47499535856).
- T12.1 diagnostic CI annotations isolated the Python failure. The existing logarithmic producer admitted an equal-degree remainder that was not proportional to the derivative of the denominator and raised a verification error before partial fractions could run. Candidate `95e9e1c3f2c82e44139cc9588fd9e3a8701e822a` checks exact proportionality during admission, preserves strict certificate verification, adds a regression, and removes the temporary annotation. [Corrected exact-head run](https://github.com/RezSat/mathematishia/actions/runs/47499775810).
- T08.1 [#165](https://github.com/RezSat/mathematishia/pull/165) merged at `3616e284e5ff95a18a491e976481bef33ddd93c1` after [exact-head CI](https://github.com/RezSat/mathematishia/actions/runs/47499788560); [integrated main CI passed](https://github.com/RezSat/mathematishia/actions/runs/47499943077).
- T11.1 [#163](https://github.com/RezSat/mathematishia/pull/163) merged at `986929633a0b3b98293f43a1802ab6079edac099) after [exact-head CI](https://github.com/RezSat/mathematishia/actions/runs/47500117610); [integrated main CI passed](https://github.com/RezSat/mathematishia/actions/runs/47500307278).
- T12.1 passed all seven jobs on the corrected head, including the installed Python wheel and source distribution tests. Independent review checked the rational-factor decomposition, derivative recomposition, and retained exclusions. Refresh against main before integration.
- [#172](https://github.com/RezSat/mathematishia/pull/172) updates capability and roadmap documentation for integrated increments. T01.2 [#173](https://github.com/RezSat/mathematishia/pull/173), `2d90bea070836048b421bf29bdf892cd3c418e80`, handles substitutions that use the symbol when both operands carry trusted history in the same construction domain. Its worktree owns the mathema definedness and expression substitution code, the kernel wrappers, and `bound_substitution.rs`. GitHub CI pending.
- T02.2 is implementing disjoint benchmark rows in the existing v2 fixture paths and documentation under `/workspace/math-worktrees/t02b`. Preserve the original cohort and holdout distinctions and reconcile exact case keys before integration.

## Stopped at user request

Six slices merged and passed the seven required jobs on integrated main: #159, #161, #167, #164, #165, and #163. Latest verified main is `986929633a0b3b98293f43a1802ab6079edac099`. The default local checkout was fast-forwarded to that commit. GitHub CI performed the test runs for this execution.

Paused further merges to conserve the user's allowance. The active local merge watcher was stopped. GitHub continues any workflows already triggered. [#160](https://github.com/RezSat/mathematishia/pull/160) was refreshed to `380518b30bafcdab146f5a45175a89b4dfe45a28`; [its exact-head CI](https://github.com/RezSat/mathematishia/actions/runs/47500479100) passed all seven jobs before this stop. Next after it is [#162](https://github.com/RezSat/mathematishia/pull/162), which needs the current base and fresh CI. Existing candidates #166, #168, #169, #170, #171, #172, and #173 passed their recorded heads and remain open. #169's corrected head resolved the Python regression. #170 and #171 have static independent review. #166 has a local test-only relocation at `f04ffa21502ea88c933beae8bbb6ceedd51b6fe4` to integrate before its next push. T02.2 was paused in its isolated worktree. Check its state before reassigning the fixture paths.

Resume with `git fetch origin main`, verify `gh pr list -R RezSat/mathematishia` and each exact-head job matrix, then integrate one reviewed PR at a time. The broader roadmap and independent release acceptance gates remain open.
