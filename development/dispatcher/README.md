# Deterministic dispatcher, qualification release 0.1

Python 3.10+ standard library only, chosen for SQLite availability and host-portable administrative tooling; all production mathematics remains native Rust. The reviewed registry is immutable for one controller run. This is **not a deployed or autonomous integration service**. The CLI validates all shards, checks research IDs and reviewed-spec digests, computes a topological order and deterministically selects eligible tasks. `BEGIN IMMEDIATE` serializes claims; unique task/worker indexes, case-aware path locks and generation/token fencing prevent duplicate live claims on one controller. Expired leases remain locked pending reconciliation, not silently reused. SQLite belongs on one trusted local filesystem, not a shared network drive. Registry changes require explicit stopped-controller migration; no automatic migration of active state.

## Commands (from repository root)

```sh
python development/dispatcher/verify_import.py
python development/dispatcher/controller.py validate
python -m unittest discover -s development/dispatcher -p 'test_*.py' -v
python development/dispatcher/launcher.py           # dry run, no writes/model calls
```

For a qualified trusted host only, outside worker paths:

```sh
python development/dispatcher/controller.py --db /trusted/mat/state.db --capacity 12 plan --capability rust --capability local-shell
python development/dispatcher/launcher.py --config /trusted/mat/host.json --db /trusted/mat/state.db --apply --max-rounds 1
```

The launcher **requires** an actual isolated sandbox runner executable approved by the operator. It passes a fixed argument vector `runner agent|test WORKTREE -- COMMAND ...`. It never uses shell interpolation or `--auto`. The runner must hide Git metadata, controller DB, host credentials and other worktrees, provide resource caps, limit provider-only network for agent and disable network for tests, and kill the entire process group on timeout. A Git worktree alone is not a sandbox. Configuration is external and ignored by Git; do not copy provider tokens into a repo. `host.example.json` is illustrative, deliberately unusable until qualified. Verify real provider pricing/quota at each start; a free model may vanish. No fallback to paid models. On failure, the launcher pauses new claims and leaves worktrees and locks intact for trusted recovery; do not delete or reissue without evidence. The host may run several rounds; submitted tasks remain locked until verification. No automatic merge or publish-to-main command exists.

The single universal worker prompt stays in `development/workers/UNIVERSAL.md`; the launcher appends internal assignment context automatically. The agent returns edits only on an authorized worktree. A trusted launcher checks scope, regular files, base ancestry, runs the four existing Rust checks in the sandbox, commits, pushes only the unique worker branch, and opens PR. All candidate files and actual CI are checked again by the read-only integration adapter. `GithubReadOnly.integrated` requires exact head, seven named matrix jobs, distinct allowlisted reviewer approval on that head, actual merged PR, merge ancestor of live main, and post-merge seven-job CI. `Controller.verify_and_record_integration` records successful evidence transactionally and unlocks dependency successors. Independent mathematical acceptance is an additional human/reviewer gate; review principals must be real and distinct. Production write integration, protected fixture custody, identity/authenticated remote API, PR rebase, registry migration, automatic archive PR and model cost/usage qualification are not implemented yet. Human-reviewed merge via existing repository protection only.

ChatGPT Instant with GitHub has no local controller, compiler or authenticated lease service here. It reads the same universal prompt and remains read-only unless a trusted assignment adapter is provided. Do not infer claim safety from concurrent issue comments. No cross-chat spawning assumed. OpenCode docs checked 2026-12-06: https://opencode.ai/docs/cli/ (noninteractive `run`, explicit provider/model, JSON output), https://opencode.ai/docs/permissions/ (deny/ask/allow), https://opencode.ai/docs/providers/ (provider credentials/config). Installed version must be checked on the actual host; docs have version-dependent configuration. No provider call was made for this implementation.
