# Continuous development

This is development tooling, separate from the mathematical engine. The
dispatcher is one host-side Python process using Git, GitHub CLI, Codex CLI
and the Rust toolchain. It does not require persistent worker chats.

## State and queue

GitHub issue #6 is the permanent coordinator checkpoint. The scheduler
reads live owner-authored issues, branch refs and PRs, and verifies the
exact main SHA against the existing seven-job CI workflow before dispatch.
Do not use a second dispatcher against the same repository. Coordinate
manual work with the integration owner. Unknown unmerged branches stop new
claims. This is a single-host design, not distributed consensus.

An approved issue contains one machine-readable block, for example:

```
<!-- continuous-queue
{"kind":"breadth","priority":80,"paths":["crates/kernel/src/limits.rs","crates/kernel/tests/limits.rs"],"depends_on":[]}
-->
```

Follow it with a concrete scope, original-domain and verification
requirements, positive/adversarial examples and public integration needs.
Paths are exact files or directory prefixes ending in /. Overlapping
ownership is serialized. Dependencies refer to closed, completed issues.
Do not put secrets in issues. Only the owner/coordinator creates approved
queue records. Shared paths are deliberately not allowed in the dispatcher;
the coordinator handles shared exports, dispatch and schema integration
unless the path is separately delegated within a nonshared module.

Each issue gets work/continuous-issue-N, created atomically at verified
main. A draft PR and the branch keep ownership reserved even after a
coding slot is freed. An unmerged branch without a known journal is not
automatically taken over. Local journals, logs and independent Git clones
live outside the source checkout, under the selected work root. A
completed handoff is not a completed mathematical assignment: the
coordinator must review, integrate and verify main.

## Host setup (Windows or Linux)

Use a dedicated low-privilege, trusted development account on an always-on
host. Install Python 3.11+, Git, GitHub CLI, Codex CLI, Rust with rustfmt and
Clippy, and the repository's normal build prerequisites. Authenticate
GitHub as RezSat and configure Git authentication with gh auth setup-git.
Authenticate Codex using an authorized account or project credentials.
Do not paste credentials into queue records or prompts. Configure an
isolated Codex workspace-write sandbox with network disabled for worker
shell commands and without unrelated connected tools or broad directory
permissions. Sandbox and path checks are complementary, not a security
boundary against arbitrary malicious code. Builds execute development
code; do not use a privileged machine or untrusted issue authors.
Check account quotas and spend limits before enabling continuous work.

After the dispatcher PR has been reviewed and merged, from a clean clone:

```powershell
cd D:\Github\mathematishia
git fetch --prune origin
git merge --ff-only origin/main
python -B -m unittest discover -s coordination -p "test_*.py"
python coordination/dispatch.py
python coordination/dispatch.py --execute --breadth 1 --refinement 1 --max-starts 2
```

The first dispatcher command is a read-only plan (it does fetch local
remote-tracking refs). The second is a two-worker smoke run. Verify logs,
journal, branches, actual local checks and draft PRs. If the smoke run
passes, a rolling run can be started with:

```powershell
python coordination/dispatch.py --execute --watch --breadth 8 --refinement 4 --max-starts 24 --minutes 360
```

These are maximum concurrent agent slots, not guaranteed simultaneous
throughput. Independent Rust verification is throttled separately
(default two jobs); separate clones may use substantial RAM/disk.
Long agent/build output streams to per-job local logs. Each assignment has a timeout, and the run has a maximum number of
starts and a deadline for new starts. Active jobs finish or time out;
the deadline does not forcibly interrupt them. A Windows Task Scheduler
or equivalent service can repeat the bounded command, with only one
instance at a time, after the smoke test. The dispatcher itself does not
install a service or spend money to create cloud infrastructure.

Create a file named PAUSE in the work root to stop new starts; remove it
to permit future starts. Default work root is the repository's sibling
.mathematishia-workers directory. Stop the process after active jobs
finish before changing configuration. OS locks release on process exit.
A later invocation can resume a journaled pre-execution claim or committed/pushed handoff. An interrupted working stage is deliberately not restarted automatically: a child process may still be running or the checkout may contain unverified changes. Confirm the prior process has stopped and review its local state before recovery. A blocked job retains its branch and logs; a timeout or unexpected remote change is not permission to reset a branch. Other disjoint issues can continue. The exact staged Git tree is checked before and after local verification and again after commit.
The coordinator can recover via a new explicitly reviewed assignment;
do not delete or reclaim a reservation with unmerged changes.

## Integration and replenishment

The existing hourly coordinator task reads #6 and live GitHub state,
reviews draft PRs, fixes bounded gaps through authorized PRs, integrates
only exact-head verified changes, and replenishes owner-authored queue
issues. Do not launch an overlapping implementation worker from that
task while a dispatcher claim exists. When no safe host is available,
the task may continue a disjoint bounded implementation directly through
available GitHub tools, explicitly reserving its own paths/branch first.
The dispatcher is not a merger and cannot close issues. A PR handoff
releases an execution slot, not its path reservation. The coordinator
is the only integration writer. Both parts stop on unresolved authority,
main CI or source-provenance conflicts.

Codex noninteractive mode:
https://developers.openai.com/codex/noninteractive

GitHub required check rules:
https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/troubleshooting-required-status-checks

If coordinator policy or dispatcher code changes on main, the running host stops admitting new jobs until it is fast-forwarded and restarted. A changed reserved issue body or overlapping live claims blocks dispatch. The dispatcher fingerprints the approved issue, checks ordinary file modes, and compares the exact tested tree with the committed tree.
