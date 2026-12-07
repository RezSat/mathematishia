from __future__ import annotations
import concurrent.futures
import json
import tempfile
import unittest
import subprocess
from pathlib import Path
from registry import load, Registry, InvalidRegistry, digest_files, overlaps, contains
from controller import Controller, Denied
from git_adapter import GithubReadOnly, REQUIRED, build_opencode_argv, prepare_worktree, committed_changes

A='a'*40; B='b'*40; C='c'*40


def write(path, data):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(data if isinstance(data,str) else json.dumps(data),encoding='utf-8')


def task(root, n, *, paths=None, deps=(), status='implementation_ready', priority=50, capabilities=('rust',)):
    i=f'MAT-TST-{n:04}'
    spec=f'development/tasks/pending/{i}.md'
    contract='development/contracts/test.md'
    evidence='development/verification/review.md'
    write(root/spec, f'Specification {i}')
    write(root/contract,'Contract')
    write(root/evidence,'Independent review fixture')
    t=dict(id=i,title=i,subsystem='test',type='implementation',priority=priority,complexity='small',capability=list(capabilities),status=status,spec_version=1,issue=None,depends_on=list(deps),research_ids=['ALG-001'],contracts=[contract],spec=spec,owns=paths or [f'crates/kernel/src/test{n}.rs'],risk='low',blockers=[])
    if status in ('implementation_ready','specification_reviewed'):
        t['review']={'reviewer':'independent-test-principal','evidence':evidence,'spec_digest':digest_files(root,[spec,contract])}
    return t


class Fixture(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory(); self.root=Path(self.tmp.name)/'repo';self.root.mkdir()
        self.db=Path(self.tmp.name)/'state.db';self.now=1000
        write(self.root/'development/research/algorithm_catalog.json',{'algorithms':[{'id':'ALG-001'}]})
        write(self.root/'development/research/architecture_questions.json',{'questions':[{'id':'A-001'}]})
        write(self.root/'development/research/26_RESEARCH_GAPS.md','G-001')
        write(self.root/'development/research/capability_matrix.json',{'finding':'F-001'})
    def tearDown(self):self.tmp.cleanup()
    def reg(self,tasks):
        write(self.root/'development/task-index/test.json',{'schema_version':1,'tasks':tasks})
        return load(self.root)
    def controller(self,tasks,capacity=12):
        return Controller(self.db,self.reg(tasks),capacity=capacity,clock=lambda:self.now)

    def test_cycle_duplicate_missing(self):
        x=task(self.root,1,deps=['MAT-TST-0002']); y=task(self.root,2,deps=['MAT-TST-0001'])
        with self.assertRaises(InvalidRegistry):self.reg([x,y])
        with self.assertRaises(InvalidRegistry):self.reg([x,x])
        with self.assertRaises(InvalidRegistry):self.reg([x])

    def test_unknown_research_and_unsafe_paths(self):
        x=task(self.root,1); x['research_ids']=['ALG-999']
        with self.assertRaises(InvalidRegistry):self.reg([x])
        for path in ('../escape','/absolute','x\\y','x/.git/config','a/CON.txt','a/trailing.','tests/independent_qa/key','Development/Task-index/shard.json'):
            with self.subTest(path=path):
                x=task(self.root,1,paths=[path])
                with self.assertRaises(InvalidRegistry):self.reg([x])

    def test_stale_review_and_missing_spec(self):
        x=task(self.root,1);write(self.root/x['spec'],'changed after review')
        with self.assertRaises(InvalidRegistry):self.reg([x])
        (self.root/x['spec']).unlink()
        with self.assertRaises(InvalidRegistry):self.reg([x])

    def test_blocked_and_wrong_capability_not_claimable(self):
        c=self.controller([task(self.root,1,status='blocked'),task(self.root,2,capabilities=('expert',))])
        self.assertEqual(c.plan(['rust']),[]);self.assertIsNone(c.claim(['rust'],A))

    def test_deterministic_priority_and_prefix_lock(self):
        x=task(self.root,1,paths=['crates/kernel/src/alpha'],priority=90)
        y=task(self.root,2,paths=['crates/kernel/src/alpha/child.rs'],priority=80)
        z=task(self.root,3,paths=['crates/kernel/src/alphabet.rs'],priority=70)
        c=self.controller([x,y,z]);self.assertEqual(c.claim(['rust'],A)['task'],x['id']);self.assertEqual(c.claim(['rust'],A)['task'],z['id']);self.assertIsNone(c.claim(['rust'],A))
        self.assertTrue(overlaps('src/FOO','src/foo/x'));self.assertFalse(overlaps('src/foo','src/foobar'));self.assertFalse(contains('src/FOO','src/foo/x'))

    def test_twenty_simultaneous_claims_single_task(self):
        c=self.controller([task(self.root,1)],capacity=20)
        with concurrent.futures.ThreadPoolExecutor(max_workers=20) as pool:r=list(pool.map(lambda _:c.claim(['rust'],A),range(20)))
        self.assertEqual(sum(x is not None for x in r),1)

    def test_twenty_simultaneous_independent_claims(self):
        c=self.controller([task(self.root,i) for i in range(1,21)],capacity=20)
        with concurrent.futures.ThreadPoolExecutor(max_workers=20) as pool:r=list(pool.map(lambda _:c.claim(['rust'],A),range(20)))
        self.assertEqual(len({x['task'] for x in r}),20);self.assertEqual(len({x['worker'] for x in r}),20);self.assertEqual(len({x['branch'] for x in r}),20)
        self.assertIsNone(c.claim(['rust'],A))

    def test_capacity_twelve(self):
        c=self.controller([task(self.root,i) for i in range(1,21)],capacity=12)
        with concurrent.futures.ThreadPoolExecutor(max_workers=20) as pool:r=list(pool.map(lambda _:c.claim(['rust'],A),range(20)))
        self.assertEqual(sum(x is not None for x in r),12)

    def test_expiry_fencing_and_recovery(self):
        c=self.controller([task(self.root,1)]); x=c.claim(['rust'],A,ttl=30);self.now+=31
        self.assertEqual(c.recover(),[(x['task'],1)]);self.assertIsNone(c.claim(['rust'],A))
        with self.assertRaises(Denied):c.heartbeat(x['task'],1,x['token'])
        with self.assertRaises(Denied):c.fail_and_release(x['task'],1,trusted_reconciliation={'worker_stopped':True})
        c.fail_and_release(x['task'],1,trusted_reconciliation={'worker_stopped':True,'branch_quarantined':True,'reviewer':'trusted','reason':'killed old process'})
        y=c.claim(['rust'],A);self.assertEqual(y['generation'],2);self.assertNotEqual(x['branch'],y['branch'])
        with self.assertRaises(Denied):c.submit(x['task'],1,x['token'],head_sha=B,changed=x['owns'],pr=1)
        with self.assertRaises(Denied):c.heartbeat(y['task'],2,x['token'])

    def test_pause_restart_and_registry_revision(self):
        x=task(self.root,1);c=self.controller([x]);c.pause('provider quota exhausted');self.assertIsNone(c.claim(['rust'],A))
        c2=Controller(self.db,load(self.root),clock=lambda:self.now);self.assertTrue(c2.inspect()['paused']);c2.resume('quota verified');self.assertIsNotNone(c2.claim(['rust'],A))
        x['title']='changed';reg=self.reg([x]);
        with self.assertRaises(Denied):Controller(self.db,reg)

    def test_dependency_requires_verified_integration(self):
        x=task(self.root,1);y=task(self.root,2,deps=[x['id']]);c=self.controller([x,y]);l=c.claim(['rust'],A)
        c.submit(l['task'],l['generation'],l['token'],head_sha=B,changed=l['owns'],pr=1)
        self.assertIsNone(c.claim(['rust'],A))
        with self.assertRaises(Denied):c.verify_and_record_integration(x['id'],1,lambda s:{'head_sha':B,'pr':1,'candidate_ci':'success'})
        good=lambda s:{'head_sha':B,'pr':1,'merge_sha':C,'candidate_ci':'success','post_merge_ci':'success','ancestor_verified':True,'reviewers':['reviewer']}
        c.verify_and_record_integration(x['id'],1,good);self.assertEqual(c.claim(['rust'],C)['task'],y['id'])
        with self.assertRaises(Denied):c.verify_and_record_integration(x['id'],1,good)

    def test_forged_or_out_of_scope_diff(self):
        c=self.controller([task(self.root,1)]);l=c.claim(['rust'],A)
        for files in ([],['crates/kernel/src/other.rs'],['development/task-index/test.json'],['crates/kernel/src/test1.rs/../../x']):
            with self.assertRaises((Denied,InvalidRegistry)):c.submit(l['task'],1,l['token'],head_sha=B,changed=files,pr=1)
        self.assertEqual(c.inspect()['attempts'][0]['status'],'active')
        with self.assertRaises(Denied):c.submit(l['task'],1,'wrong-token',head_sha=B,changed=l['owns'],pr=1)

    def test_simulated_crash_rollback(self):
        c=self.controller([task(self.root,1)])
        with self.assertRaises(RuntimeError):
            with c.transaction() as conn:
                conn.execute("UPDATE metadata SET value='1' WHERE key='paused'")
                raise RuntimeError('simulated crash before commit')
        self.assertFalse(c.inspect()['paused']);self.assertIsNotNone(c.claim(['rust'],A))

    def test_concurrent_integration_exactly_once(self):
        c=self.controller([task(self.root,1)]);l=c.claim(['rust'],A);c.submit(l['task'],1,l['token'],head_sha=B,changed=l['owns'],pr=1)
        good=lambda s:{'head_sha':B,'pr':1,'merge_sha':C,'candidate_ci':'success','post_merge_ci':'success','ancestor_verified':True,'reviewers':['reviewer']}
        def attempt(_):
            try:c.verify_and_record_integration(l['task'],1,good);return True
            except Denied:return False
        with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:r=list(pool.map(attempt,range(8)))
        self.assertEqual(sum(r),1)

    def test_model_selection_fail_closed(self):
        self.assertEqual(build_opencode_argv('provider/free',{'provider/free'},'prompt')[0:3],['opencode','run','--format'])
        with self.assertRaises(Denied):build_opencode_argv('provider/paid',{'provider/free'},'prompt')
        with self.assertRaises(Denied):build_opencode_argv('provider/free',set(),'prompt')

    def test_real_git_worktree_and_path_check(self):
        def git(*args,cwd=self.root):return subprocess.check_output(['git','-C',str(cwd),*args],stderr=subprocess.DEVNULL).decode().strip()
        git('init','-b','main');git('config','user.name','Fixture');git('config','user.email','fixture@example.invalid')
        write(self.root/'crates/kernel/src/a.rs','base\n');git('add','.');git('commit','-m','base');base=git('rev-parse','HEAD');git('update-ref','refs/remotes/origin/main',base)
        lease={'branch':'work/mat-tst-0001-g1-12345678','base_sha':base,'owns':['crates/kernel/src/a.rs']}
        work=prepare_worktree(self.root,Path(self.tmp.name)/'worktrees',lease,execute=True)
        self.assertTrue(work.is_dir());self.assertEqual(git('rev-parse','HEAD',cwd=work),base)
        write(work/'crates/kernel/src/a.rs','new\n');git('add','crates/kernel/src/a.rs',cwd=work);git('commit','-m','owned',cwd=work);head=git('rev-parse','HEAD',cwd=work)
        self.assertEqual(committed_changes(self.root,lease,head),['crates/kernel/src/a.rs'])
        write(work/'crates/kernel/src/b.rs','unowned\n');git('add','crates/kernel/src/b.rs',cwd=work);git('commit','-m','unowned',cwd=work);head=git('rev-parse','HEAD',cwd=work)
        with self.assertRaises(Denied):committed_changes(self.root,lease,head)


class FakeGithub(GithubReadOnly):
    def __init__(self):
        super().__init__(Path('.'),{'reviewer'});self.head=B;self.merged=True;self.ci_status='success';self.reviewer='reviewer';self.review_commit=B;self.ancestor=True;self.missing_job=False
    def get(self,route):
        if '/pulls/1/files' in route:return [{'filename':'crates/kernel/src/test1.rs'}]
        if '/pulls/1/reviews' in route:return [{'id':1,'user':{'login':self.reviewer},'state':'APPROVED','commit_id':self.review_commit}]
        if route.endswith('/pulls/1'):return {'base':{'ref':'main','repo':{'full_name':'RezSat/mathematishia'}},'head':{'repo':{'full_name':'RezSat/mathematishia'},'ref':'work/mat-tst-0001-g1-12345678','sha':self.head},'merged':self.merged,'merge_commit_sha':C,'state':'closed' if self.merged else 'open','draft':False,'mergeable':True,'changed_files':1,'user':{'login':'worker'}}
        if '/workflows/ci.yml/runs' in route:
            event='push' if 'event=push' in route else 'pull_request';sha=C if event=='push' else B
            return {'total_count':1,'workflow_runs':[{'head_sha':sha,'event':event,'path':'.github/workflows/ci.yml','status':'completed','conclusion':self.ci_status,'run_number':1,'id':123}]}
        if '/actions/runs/' in route:
            jobs=[{'name':n,'status':'completed','conclusion':'success'} for n in sorted(REQUIRED)];jobs=jobs[:-1] if self.missing_job else jobs;return {'total_count':len(jobs),'jobs':jobs}
        if '/git/ref/heads/main' in route:return {'object':{'sha':C}}
        if '/compare/' in route:return {'status':'identical' if self.ancestor else 'diverged','merge_base_commit':{'sha':C if self.ancestor else A}}
        raise AssertionError(route)


class IntegrationTest(unittest.TestCase):
    def assignment(self):return {'task':'MAT-TST-0001','generation':1,'worker':'id','base_sha':A,'branch':'work/mat-tst-0001-g1-12345678','head_sha':B,'pr':1,'owned':['crates/kernel/src/test1.rs']}
    def test_verified_integration(self):self.assertTrue(FakeGithub().integrated(self.assignment())['ancestor_verified'])
    def test_reject_stale_head_missing_ci_wrong_review_and_no_ancestor(self):
        for attr,val in [('head',A),('merged',False),('ci_status','failure'),('reviewer','worker'),('review_commit',A),('ancestor',False),('missing_job',True)]:
            with self.subTest(attr=attr):
                gh=FakeGithub();setattr(gh,attr,val)
                with self.assertRaises(Denied):gh.integrated(self.assignment())

if __name__=='__main__':unittest.main()
