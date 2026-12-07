"""Opt-in OpenCode host launcher. Never run on a worker-controlled host.

The operator supplies an independently reviewed sandbox runner; no sandbox is
assumed from Git worktrees alone. Dry-run is default. No automatic merging.
"""
from __future__ import annotations
import argparse
import concurrent.futures
import hashlib
import json
import os
import re
import subprocess
import time
from pathlib import Path
from controller import Controller, Denied
from registry import load, strict_json, checked_path
from git_adapter import REPO, build_opencode_argv, prepare_worktree, committed_changes, git, git_text, run

CHECKS = [
    ['cargo','fmt','--all','--','--check'],
    ['cargo','check','--workspace','--all-targets','--all-features','--locked'],
    ['cargo','clippy','--workspace','--all-targets','--all-features','--locked','--','-D','warnings'],
    ['cargo','test','--workspace','--all-features','--locked'],
]


def approved_config(path: Path, root: Path):
    cfg=strict_json(path)
    required={'sandbox_runner','approved_free_models','model','provider_verified_at','sandbox_qualification','workspace_root','log_root','max_workers','timeout_seconds','capabilities'}
    if not isinstance(cfg,dict) or required-cfg.keys():raise Denied('incomplete host configuration')
    runner=Path(cfg['sandbox_runner'])
    if not runner.is_absolute() or not runner.is_file() or not os.access(runner,os.X_OK):raise Denied('approved sandbox runner unavailable')
    # The runner and logs must not be controlled by the source checkout/agent.
    for p in [runner.resolve(),Path(cfg['workspace_root']).resolve(),Path(cfg['log_root']).resolve(),path.resolve()]:
        if p==root or root in p.parents:raise Denied('host configuration/runner/logs must be outside repository')
    if not cfg['sandbox_qualification'] or not isinstance(cfg['provider_verified_at'],(int,float)) or not 0<=time.time()-cfg['provider_verified_at']<=86400:raise Denied('sandbox qualification or current zero-cost provider check missing')
    if not isinstance(cfg['approved_free_models'],list) or cfg['model'] not in cfg['approved_free_models']:raise Denied('model not explicitly free-approved')
    if type(cfg['max_workers']) is not int or not 1<=cfg['max_workers']<=20 or type(cfg['timeout_seconds']) is not int or not 60<=cfg['timeout_seconds']<=86400:raise Denied('host worker/time budget invalid')
    if not isinstance(cfg['capabilities'],list) or not cfg['capabilities']:raise Denied('capabilities missing')
    return cfg


def changed_paths(work: Path):
    def decode(raw):return [p for p in raw.decode('utf-8').split('\0') if p]
    return sorted(set(decode(git(work,'diff','--name-only','--no-renames','-z','HEAD')) + decode(git(work,'ls-files','--others','--exclude-standard','-z'))))


def candidate_fingerprint(work: Path, paths):
    h=hashlib.sha256()
    for path in paths:
        p=checked_path(work,path)
        h.update(path.encode()+b'\0')
        if p.exists():
            if not p.is_file():raise Denied('non-regular worktree change')
            h.update(hashlib.sha256(p.read_bytes()).digest())
        else:h.update(b'deleted')
    return h.hexdigest()


def prompt_for(root: Path, lease):
    # Internal assignment context, not an additional owner-facing prompt.
    text=checked_path(root,'development/workers/UNIVERSAL.md',existing=True).read_text(encoding='utf-8')
    safe={k:lease[k] for k in ('task','generation','worker','base_sha','branch','owns','spec')}
    return text+'\n\nTrusted controller assignment (already claimed; do not claim again):\n'+json.dumps(safe,indent=2)+'\nUse the mounted workspace. Do not invoke git push, GitHub, controller database, or merge; return edits only. The trusted launcher stages, tests and submits.\n'


def run_sandbox(cfg, work, log, mode, command, controller, lease):
    """Runner protocol: sandbox_runner MODE WORKTREE -- COMMAND ARGS...

    Runner must enforce separate OS identity/container, read/write worktree but
    no host git metadata, no controller DB, no merge credentials, bounded CPU,
    memory/disk, and provider-only egress for agent/offline for tests. This Python
    code cannot prove an arbitrary runner actually enforces those restrictions.
    """
    args=[cfg['sandbox_runner'],mode,str(work),'--',*command]
    log.parent.mkdir(parents=True,exist_ok=True)
    start=time.monotonic()
    with log.open('xb') as out:
        proc=subprocess.Popen(args,stdout=out,stderr=subprocess.STDOUT,cwd=work)
        try:
            while proc.poll() is None:
                if time.monotonic()-start>cfg['timeout_seconds']:
                    proc.terminate()
                    try:proc.wait(timeout=10)
                    except subprocess.TimeoutExpired:proc.kill();proc.wait()
                    raise Denied('sandbox execution time budget exceeded')
                controller.heartbeat(lease['task'],lease['generation'],lease['token'])
                time.sleep(2)
            if proc.returncode!=0:raise Denied(f'{mode} failed with exit {proc.returncode}')
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:proc.wait(timeout=10)
                except subprocess.TimeoutExpired:proc.kill();proc.wait()
    return {'mode':mode,'command':command[:4] if mode=='agent' else command,'exit':0,'log':str(log)}


def one(root: Path, controller: Controller, cfg: dict):
    # GitHub fetch is host-authorized; no credential is supplied to model tools.
    base=git_text(root,'rev-parse','refs/remotes/origin/main')
    lease=controller.claim(cfg['capabilities'],base)
    if not lease:return None
    try:
        work=prepare_worktree(root,Path(cfg['workspace_root']),lease,execute=True)
        logs=Path(cfg['log_root'])/lease['branch'].split('/')[-1]
        prompt=prompt_for(root,lease)
        cmd=build_opencode_argv(cfg['model'],set(cfg['approved_free_models']),prompt)
        evidence=[run_sandbox(cfg,work,logs/'agent.log','agent',cmd,controller,lease)]
        if git_text(work,'rev-parse','HEAD')!=base or git_text(work,'branch','--show-current')!=lease['branch']:
            raise Denied('worker modified Git history or branch')
        paths=changed_paths(work);Controller.validate_changes(lease['owns'],paths)
        fingerprint=candidate_fingerprint(work,paths)
        for index,check in enumerate(CHECKS):
            evidence.append(run_sandbox(cfg,work,logs/f'check-{index}.log','test',check,controller,lease))
        paths_after=changed_paths(work)
        if paths_after!=paths or candidate_fingerprint(work,paths_after)!=fingerprint:raise Denied('verification changed candidate bytes or paths')
        Controller.validate_changes(lease['owns'],paths_after)
        for path in paths_after:checked_path(work,path)
        git(work,'add','--',*paths_after)
        git(work,'commit','-m',f"Implement {lease['task']} (generation {lease['generation']})")
        head=git_text(work,'rev-parse','HEAD')
        actual=committed_changes(root,lease,head)
        # No forced pushes, no automatic rebase or merge. If main changed, hold.
        git(root,'fetch','origin','main')
        if git_text(root,'rev-parse','refs/remotes/origin/main')!=base:raise Denied('main moved; trusted reconciliation required')
        controller.heartbeat(lease['task'],lease['generation'],lease['token'])
        git(work,'push','origin',f"HEAD:refs/heads/{lease['branch']}")
        body=json.dumps({'task':lease['task'],'generation':lease['generation'],'base':base,'head':head,'changed':actual,'local_checks':[x for x in evidence if x['mode']=='test'],'limitations':'Independent exact-head review and CI pending. No automatic merge.'},indent=2)
        url=run(['gh','pr','create','--repo',REPO,'--base','main','--head',lease['branch'],'--title',f"{lease['task']}: bounded implementation",'--body',body],cwd=root).decode().strip()
        match=re.fullmatch(r'https://github\.com/RezSat/mathematishia/pull/(\d+)',url)
        if not match:raise Denied('PR URL not confirmed; reconcile pushed branch')
        controller.submit(lease['task'],lease['generation'],lease['token'],head_sha=head,changed=actual,pr=int(match.group(1)))
        return {'task':lease['task'],'pr':url,'state':'submitted'}
    except Exception as exc:
        # Preserve locks and worktree. A provider failure is not task failure
        # proof; no reissue until trusted reconciliation. Stop new claims.
        controller.pause(f"{lease['task']} generation {lease['generation']}: {type(exc).__name__}; inspect logs and reconcile")
        return {'task':lease['task'],'state':'paused_for_reconciliation','error':type(exc).__name__,'message':str(exc)[:500]}


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--root',type=Path,default=Path(__file__).resolve().parents[2]);p.add_argument('--config',type=Path);p.add_argument('--db',type=Path);p.add_argument('--apply',action='store_true');p.add_argument('--max-rounds',type=int,default=1);a=p.parse_args()
    root=a.root.resolve();reg=load(root)
    if not a.apply:
        print(json.dumps({'dry_run':True,'ready_records':sum(t['status']=='implementation_ready' for t in reg.tasks.values()),'warning':'No workers launched, no provider calls, no branches pushed.'},indent=2));return
    if not a.config or not a.db or not 1<=a.max_rounds<=100:p.error('trusted config, DB and valid round count required')
    cfg=approved_config(a.config,root)
    if not any(t['status']=='implementation_ready' for t in reg.tasks.values()):
        print(json.dumps({'ready_records':0,'workers_launched':0}));return
    if root==a.db.resolve() or root in a.db.resolve().parents or Path(cfg['workspace_root']).resolve() in a.db.resolve().parents:raise Denied('DB must be outside worker/checkouts')
    if not git_text(root,'remote','get-url','origin') in ('https://github.com/RezSat/mathematishia.git','git@github.com:RezSat/mathematishia.git'):raise Denied('wrong origin')
    git(root,'fetch','origin','main')
    if git_text(root,'rev-parse','HEAD')!=git_text(root,'rev-parse','refs/remotes/origin/main'):raise Denied('controller must run reviewed integrated main')
    ctl=Controller(a.db,reg,capacity=cfg['max_workers'])
    for _ in range(a.max_rounds):
        if not ctl.plan(cfg['capabilities']):break
        with concurrent.futures.ThreadPoolExecutor(max_workers=cfg['max_workers']) as pool:
            results=list(pool.map(lambda _:one(root,ctl,cfg),range(cfg['max_workers'])))
        print(json.dumps([r for r in results if r],indent=2))
        if ctl.inspect()['paused']:break

if __name__=='__main__':main()
