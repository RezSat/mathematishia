"""Trusted host adapters. No shell interpolation, no merge or push command.

A worker receives a worktree and a bounded task; a privileged host separately
checks the Git objects and GitHub evidence. Worktrees are isolation for Git,
not an OS security sandbox. The host must provision actual isolation first.
"""
from __future__ import annotations
import json
import os
import re
import subprocess
from pathlib import Path
from controller import Controller, Denied
from registry import SHA, checked_path

REPO = "RezSat/mathematishia"
REQUIRED = frozenset({"checks (ubuntu-latest)", "checks (windows-latest)",
    "wheel (ubuntu-latest, Python 3.10)", "wheel (ubuntu-latest, Python 3.12)",
    "wheel (windows-latest, Python 3.12)", "wheel (macos-latest, Python 3.12)",
    "source distribution rebuild (Python 3.12)"})
BRANCH = re.compile(r"work/mat-[a-z0-9]+-[0-9]{4,8}-g[1-9][0-9]*-[a-f0-9]{8}\Z")
MODEL = re.compile(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.:-]+\Z")


def run(args, *, cwd=None, timeout=90, env=None):
    # Executable and argument vector originate in trusted host code, not a model.
    return subprocess.run(args, cwd=cwd, env=env, timeout=timeout, check=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout


def git(root: Path, *args: str):
    return run(["git", "-c", "core.hooksPath=/dev/null", "-C", str(root), *args])


def git_text(root, *args):
    return git(root,*args).decode("utf-8").strip()


def prepare_worktree(root: Path, workspace_root: Path, lease: dict, *, execute=False):
    if not SHA.fullmatch(lease.get("base_sha", "")) or not BRANCH.fullmatch(lease.get("branch", "")):
        raise Denied("invalid pinned assignment")
    if git_text(root,"status","--porcelain","--untracked-files=no"):
        raise Denied("trusted checkout must be clean")
    if git_text(root,"rev-parse","refs/remotes/origin/main") != lease['base_sha']:
        raise Denied("assignment base not current verified origin/main")
    if git_text(root,"cat-file","-t",lease['base_sha']) != 'commit':
        raise Denied("base is not a commit")
    wroot=workspace_root.resolve()
    dest=wroot/lease['branch'].split('/')[-1]
    if dest.exists() or dest.is_symlink() or dest==root.resolve() or root.resolve() in dest.parents:
        raise Denied("worktree path must be new and outside controller checkout")
    if execute:
        wroot.mkdir(parents=True,exist_ok=True)
        git(root,"worktree","add","-b",lease['branch'],str(dest),lease['base_sha'])
    return dest


def committed_changes(root: Path, lease: dict, head_sha: str) -> list[str]:
    if not SHA.fullmatch(head_sha) or not SHA.fullmatch(lease['base_sha']):
        raise Denied("invalid commit SHA")
    git(root,"merge-base","--is-ancestor",lease['base_sha'],head_sha)
    # Merge commits and arbitrary ancestry from other workers are not admitted.
    if git_text(root,"rev-list","--merges",f"{lease['base_sha']}..{head_sha}"):
        raise Denied("worker history contains a merge")
    names=git(root,"diff","--name-only","--no-renames","-z",lease['base_sha'],head_sha).decode('utf-8').split('\0')
    paths=[x for x in names if x]
    Controller.validate_changes(lease['owns'],paths)
    # Symlinks and submodules are forbidden, including in newly added paths.
    for path in paths:
        raw=git(root,"ls-tree","-z",head_sha,"--",path)
        for record in raw.split(b'\0'):
            if record and not record.startswith((b'100644 ',b'100755 ')):
                raise Denied(f"non-regular candidate file: {path}")
    return paths


def build_opencode_argv(model: str, approved_free_models: set[str], prompt: str, *, agent: str="build"):
    # Provider model prices/limits are verified by host at each run. Explicit
    # allowlist: no fallback to a paid model, no implicit default, no --auto.
    if not MODEL.fullmatch(model) or model not in approved_free_models:
        raise Denied("model is not explicitly approved zero-cost")
    if agent not in ('build','plan'):
        raise Denied("unsupported agent")
    if not prompt or len(prompt)>200_000:
        raise Denied("invalid prompt")
    return ["opencode","run","--format","json","--model",model,"--agent",agent,prompt]


class GithubReadOnly:
    """GitHub CLI GET adapter used by a separately trusted integration reviewer."""
    def __init__(self, root: Path, reviewers: set[str]):
        if not reviewers or any(not re.fullmatch(r"[A-Za-z0-9-]+",s) for s in reviewers):
            raise Denied("explicit independent reviewer allowlist required")
        self.root=root
        self.reviewers={x.casefold() for x in reviewers}

    def get(self, route: str):
        if not route.startswith(f"repos/{REPO}/"):
            raise Denied("wrong repository")
        return json.loads(run(["gh","api","--method","GET",route],cwd=self.root).decode('utf-8'))

    def pages(self, route: str):
        result=[]
        for i in range(1,101):
            data=self.get(route+('&' if '?' in route else '?')+f"per_page=100&page={i}")
            if not isinstance(data,list):
                raise Denied("unexpected paginated response")
            result.extend(data)
            if len(data)<100:return result
        raise Denied("pagination limit exceeded")

    def ci(self, sha: str, event: str):
        if not SHA.fullmatch(sha) or event not in ('pull_request','push'):
            raise Denied("invalid CI lookup")
        d=self.get(f"repos/{REPO}/actions/workflows/ci.yml/runs?head_sha={sha}&event={event}&per_page=100")
        if d['total_count']>100:
            raise Denied("too many workflow runs; investigate")
        runs=[r for r in d['workflow_runs'] if r['head_sha']==sha and r['event']==event and r.get('path','').split('@')[0]=='.github/workflows/ci.yml']
        if not runs:
            raise Denied("missing exact-head workflow")
        # Latest attempt/run controls; never select an older passing run after failure.
        latest=max(runs,key=lambda r:(r['run_number'],r.get('run_attempt',1)))
        if latest['status']!='completed' or latest['conclusion']!='success':
            raise Denied("exact-head CI not successful")
        jobs=self.get(f"repos/{REPO}/actions/runs/{latest['id']}/jobs?filter=latest&per_page=100")
        if jobs['total_count']!=len(jobs['jobs']) or jobs['total_count']!=len(REQUIRED) or {j['name'] for j in jobs['jobs']}!=REQUIRED or any(j['conclusion']!='success' or j['status']!='completed' for j in jobs['jobs']):
            raise Denied("required matrix missing or unsuccessful")
        return latest['id']

    def candidate(self, assignment: dict, *, require_merged=False):
        pr=self.get(f"repos/{REPO}/pulls/{assignment['pr']}")
        if pr['base']['ref']!='main' or pr['base']['repo']['full_name']!=REPO or pr['head']['repo']['full_name']!=REPO or pr['head']['ref']!=assignment['branch'] or pr['head']['sha']!=assignment['head_sha']:
            raise Denied("PR source/head/base mismatch")
        if require_merged and not pr.get('merged'):
            raise Denied("PR not merged")
        if not require_merged and (pr['state']!='open' or pr.get('draft') or pr.get('mergeable') is not True):
            raise Denied("PR not merge-ready")
        files=self.pages(f"repos/{REPO}/pulls/{assignment['pr']}/files")
        if len(files)!=pr['changed_files']:
            raise Denied("PR file list incomplete")
        paths=[]
        for f in files:
            paths.append(f['filename'])
            if f.get('previous_filename'):paths.append(f['previous_filename'])
        owned=json.loads(assignment['owned']) if isinstance(assignment['owned'],str) else assignment['owned']
        Controller.validate_changes(owned,paths)
        reviews=self.pages(f"repos/{REPO}/pulls/{assignment['pr']}/reviews")
        # Do not accept worker/author review, stale review, dismissed review, or
        # latest changes-requested. Only trusted independently identified humans
        # or configured independent review principals may approve.
        latest={}
        for rev in sorted(reviews,key=lambda r:r['id']):
            login=rev['user']['login'].casefold()
            if rev['state'] in ('APPROVED','CHANGES_REQUESTED','DISMISSED'):
                latest[login]=rev
        author=pr['user']['login'].casefold()
        if any(r['state']=='CHANGES_REQUESTED' for u,r in latest.items() if u in self.reviewers):
            raise Denied("independent reviewer requested changes")
        approvals=sorted(u for u,r in latest.items() if u in self.reviewers and u!=author and r['state']=='APPROVED' and r.get('commit_id')==assignment['head_sha'])
        if not approvals:
            raise Denied("no independent exact-head approval")
        run_id=self.ci(assignment['head_sha'],'pull_request')
        return pr,approvals,run_id

    def integrated(self, assignment: dict):
        pr,reviewers,run_id=self.candidate(assignment,require_merged=True)
        merge_sha=pr.get('merge_commit_sha')
        if not isinstance(merge_sha,str) or not SHA.fullmatch(merge_sha):
            raise Denied("missing merge commit")
        main=self.get(f"repos/{REPO}/git/ref/heads/main")['object']['sha']
        cmp=self.get(f"repos/{REPO}/compare/{merge_sha}...{main}")
        if cmp['status'] not in ('ahead','identical') or cmp['merge_base_commit']['sha']!=merge_sha:
            raise Denied("merge is not ancestor of live main")
        post=self.ci(merge_sha,'push')
        # Verify the PR still refers to the same candidate after all I/O.
        again=self.get(f"repos/{REPO}/pulls/{assignment['pr']}")
        if again['head']['sha']!=assignment['head_sha'] or again.get('merge_commit_sha')!=merge_sha or not again.get('merged'):
            raise Denied("PR changed while verifying")
        return {'head_sha':assignment['head_sha'],'pr':assignment['pr'],'merge_sha':merge_sha,'candidate_ci':'success','candidate_run':run_id,'post_merge_ci':'success','post_merge_run':post,'ancestor_verified':True,'main_sha':main,'reviewers':reviewers}
