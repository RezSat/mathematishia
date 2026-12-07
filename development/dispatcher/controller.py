"""Local, single-authority task lease controller. No network or paid calls.

SQLite transaction boundaries serialize claims. Workers never get the database or
integration credential. A host service/launcher, not a worker prompt, owns it.
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
import hmac
import json
import secrets
import sqlite3
import time
import uuid
from pathlib import Path

from registry import Registry, SHA, InvalidRegistry, load, overlaps, contains, PROTECTED

LOCKING = ("active", "submitted", "recovery_pending", "verified")

class Denied(RuntimeError):
    pass


def token_hash(token: str) -> str:
    return hashlib.sha256(token.encode()).hexdigest()


class Controller:
    def __init__(self, db: Path, registry: Registry, *, capacity: int = 12, clock=time.time):
        if not 1 <= capacity <= 100:
            raise ValueError("capacity must be 1..100")
        self.db = Path(db).resolve()
        self.registry = registry
        self.capacity = capacity
        self.clock = clock
        # DB must be on one trusted host, outside worker worktrees.
        self.db.parent.mkdir(parents=True, exist_ok=True)
        with self.transaction() as conn:
            conn.execute("CREATE TABLE IF NOT EXISTS metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL)")
            conn.execute("""CREATE TABLE IF NOT EXISTS attempt (
                task TEXT NOT NULL, generation INTEGER NOT NULL, worker TEXT NOT NULL,
                token_hash TEXT NOT NULL, base_sha TEXT NOT NULL, branch TEXT NOT NULL,
                status TEXT NOT NULL, expires REAL NOT NULL, owned TEXT NOT NULL,
                head_sha TEXT, pr INTEGER, evidence TEXT, PRIMARY KEY(task,generation))""")
            conn.execute("CREATE UNIQUE INDEX IF NOT EXISTS one_live_task ON attempt(task) WHERE status IN ('active','submitted','recovery_pending','verified')")
            conn.execute("CREATE UNIQUE INDEX IF NOT EXISTS one_live_worker ON attempt(worker) WHERE status IN ('active','submitted','recovery_pending','verified')")
            conn.execute("CREATE TABLE IF NOT EXISTS event (seq INTEGER PRIMARY KEY AUTOINCREMENT, at REAL NOT NULL, kind TEXT NOT NULL, task TEXT, generation INTEGER, detail TEXT NOT NULL)")
            conn.execute("INSERT OR IGNORE INTO metadata VALUES ('registry',?)", (registry.revision,))
            conn.execute("INSERT OR IGNORE INTO metadata VALUES ('paused','0')")
            conn.execute("INSERT OR IGNORE INTO metadata VALUES ('capacity',?)", (str(capacity),))
            self._check_registry(conn)
            if conn.execute("SELECT value FROM metadata WHERE key='capacity'").fetchone()[0] != str(capacity):
                raise Denied("controller capacity differs from initialized state; stop and reconcile")

    @contextlib.contextmanager
    def transaction(self):
        conn = sqlite3.connect(self.db, timeout=15, isolation_level=None)
        conn.row_factory = sqlite3.Row
        try:
            conn.execute("PRAGMA busy_timeout=15000")
            conn.execute("PRAGMA foreign_keys=ON")
            conn.execute("BEGIN IMMEDIATE")
            yield conn
            conn.execute("COMMIT")
        except BaseException:
            if conn.in_transaction:
                conn.execute("ROLLBACK")
            raise
        finally:
            conn.close()

    def _check_registry(self, conn):
        if conn.execute("SELECT value FROM metadata WHERE key='registry'").fetchone()[0] != self.registry.revision:
            raise Denied("registry revision changed; explicit trusted migration required")

    def _event(self, conn, kind, task=None, generation=None, detail=None):
        conn.execute("INSERT INTO event(at,kind,task,generation,detail) VALUES (?,?,?,?,?)", (self.clock(), kind, task, generation, json.dumps(detail or {}, sort_keys=True)))

    def _expire(self, conn):
        for row in conn.execute("SELECT task,generation FROM attempt WHERE status='active' AND expires<=?", (self.clock(),)).fetchall():
            conn.execute("UPDATE attempt SET status='recovery_pending' WHERE task=? AND generation=?", (row['task'], row['generation']))
            self._event(conn, "expired", row['task'], row['generation'])

    def _active(self, conn):
        return conn.execute("SELECT * FROM attempt WHERE status IN ('active','submitted','recovery_pending','verified')").fetchall()

    def _completed(self, conn):
        # Registry 'completed' records are trusted only from the reviewed, pinned
        # registry. They must include a verified integration evidence file.
        result = {i for i, t in self.registry.tasks.items() if t['status'] == 'completed'}
        result.update(r[0] for r in conn.execute("SELECT task FROM attempt WHERE status='completed'"))
        return result

    def _eligible(self, conn, capabilities):
        if conn.execute("SELECT value FROM metadata WHERE key='paused'").fetchone()[0] == '1':
            return []
        completed = self._completed(conn)
        active = self._active(conn)
        if len(active) >= self.capacity:
            return []
        live = {r['task'] for r in active}
        ownership = [p for r in active for p in json.loads(r['owned'])]
        return [t for t in self.registry.ordered()
                if t['status']=='implementation_ready' and t['id'] not in completed | live
                and set(t['depends_on']) <= completed and set(t['capability']) <= capabilities
                and not any(overlaps(p,q) for p in t['owns'] for q in ownership)]

    def plan(self, capabilities):
        with self.transaction() as conn:
            self._check_registry(conn)
            self._expire(conn)
            return [t['id'] for t in self._eligible(conn, set(capabilities))]

    def claim(self, capabilities, base_sha: str, *, ttl: int = 900):
        if not isinstance(base_sha, str) or not SHA.fullmatch(base_sha) or not 30 <= ttl <= 86400:
            raise ValueError("invalid base SHA or lease duration")
        with self.transaction() as conn:
            self._check_registry(conn)
            self._expire(conn)
            tasks = self._eligible(conn, set(capabilities))
            if not tasks:
                return None
            task = tasks[0]
            gen = conn.execute("SELECT COALESCE(MAX(generation),0)+1 FROM attempt WHERE task=?", (task['id'],)).fetchone()[0]
            worker = str(uuid.uuid4())
            token = secrets.token_urlsafe(32)
            # Each generation has a unique branch; no force update/reuse.
            branch = f"work/{task['id'].lower()}-g{gen}-{worker[:8]}"
            until = self.clock() + ttl
            conn.execute("INSERT INTO attempt(task,generation,worker,token_hash,base_sha,branch,status,expires,owned) VALUES (?,?,?,?,?,?,?,?,?)",
                         (task['id'],gen,worker,token_hash(token),base_sha,branch,'active',until,json.dumps(task['owns'])))
            self._event(conn, 'claimed', task['id'], gen, {'worker':worker,'base_sha':base_sha,'branch':branch})
            return {'task':task['id'],'generation':gen,'worker':worker,'token':token,'base_sha':base_sha,'branch':branch,'expires':until,'owns':task['owns'],'spec':task['spec']}

    def _fenced(self, conn, task, generation, token, states=('active',)):
        self._check_registry(conn)
        row = conn.execute("SELECT * FROM attempt WHERE task=? AND generation=?", (task,generation)).fetchone()
        if row is None or not isinstance(token,str) or not hmac.compare_digest(row['token_hash'],token_hash(token)) or row['status'] not in states:
            raise Denied("invalid, stale or inactive assignment")
        if row['status']=='active' and row['expires'] <= self.clock():
            raise Denied("lease expired; run recovery reconciliation")
        return row

    def heartbeat(self, task, generation, token, *, ttl=900):
        if not 30 <= ttl <= 86400:
            raise ValueError("invalid TTL")
        with self.transaction() as conn:
            self._fenced(conn,task,generation,token)
            expires = self.clock()+ttl
            conn.execute("UPDATE attempt SET expires=? WHERE task=? AND generation=?",(expires,task,generation))
            self._event(conn,'heartbeat',task,generation)
            return expires

    @staticmethod
    def validate_changes(owned, changed):
        if not changed:
            raise Denied("empty change set")
        for p in changed:
            if any(overlaps(p,q) for q in PROTECTED) or not any(contains(q,p) for q in owned):
                raise Denied(f"unowned or protected change: {p}")

    def submit(self, task, generation, token, *, head_sha, changed, pr):
        # Only trusted launcher calls submit after deriving `changed` from actual
        # Git objects; external worker reports are not accepted as evidence.
        if not isinstance(head_sha,str) or not SHA.fullmatch(head_sha) or type(pr) is not int or pr<=0:
            raise Denied("invalid candidate head or PR")
        with self.transaction() as conn:
            row=self._fenced(conn,task,generation,token)
            self.validate_changes(json.loads(row['owned']),changed)
            if head_sha==row['base_sha']:
                raise Denied("no candidate commit")
            conn.execute("UPDATE attempt SET status='submitted',head_sha=?,pr=? WHERE task=? AND generation=?",(head_sha,pr,task,generation))
            self._event(conn,'submitted',task,generation,{'head_sha':head_sha,'pr':pr,'changed':list(changed)})

    def pause(self, reason):
        if not isinstance(reason,str) or not reason.strip():
            raise ValueError("pause reason required")
        with self.transaction() as conn:
            self._check_registry(conn)
            conn.execute("UPDATE metadata SET value='1' WHERE key='paused'")
            self._event(conn,'paused',detail={'reason':reason})

    def resume(self, reason):
        if not isinstance(reason,str) or not reason.strip():
            raise ValueError("resume reason required")
        with self.transaction() as conn:
            self._check_registry(conn)
            conn.execute("UPDATE metadata SET value='0' WHERE key='paused'")
            self._event(conn,'resumed',detail={'reason':reason})

    def recover(self):
        """Mark expired leases; never release paths merely on a timeout."""
        with self.transaction() as conn:
            self._check_registry(conn)
            self._expire(conn)
            return [(r['task'],r['generation']) for r in self._active(conn) if r['status']=='recovery_pending']

    def fail_and_release(self, task, generation, *, trusted_reconciliation):
        """Controller authority only, after terminating worker and quarantining PR/branch.

        The evidence is an audit trail, not automatic proof that a process was stopped.
        The host operator or verified recovery adapter is the trust boundary.
        """
        if not isinstance(trusted_reconciliation,dict) or not trusted_reconciliation.get('worker_stopped') or not trusted_reconciliation.get('branch_quarantined') or not trusted_reconciliation.get('reviewer') or not trusted_reconciliation.get('reason'):
            raise Denied("explicit trusted recovery evidence required")
        with self.transaction() as conn:
            self._check_registry(conn)
            self._expire(conn)
            row=conn.execute("SELECT * FROM attempt WHERE task=? AND generation=?",(task,generation)).fetchone()
            if row is None or row['status'] not in LOCKING:
                raise Denied("assignment not recoverable")
            conn.execute("UPDATE attempt SET status='failed',evidence=? WHERE task=? AND generation=?",(json.dumps(trusted_reconciliation,sort_keys=True),task,generation))
            self._event(conn,'failed',task,generation,trusted_reconciliation)

    def inspect(self):
        with self.transaction() as conn:
            self._check_registry(conn)
            self._expire(conn)
            rows = [dict(r) for r in conn.execute("SELECT task,generation,worker,base_sha,branch,status,expires,owned,head_sha,pr,evidence FROM attempt ORDER BY task,generation")]
            return {'registry':self.registry.revision,'capacity':self.capacity,'paused':conn.execute("SELECT value FROM metadata WHERE key='paused'").fetchone()[0]=='1','attempts':rows}

    def verify_and_record_integration(self, task, generation, verifier):
        """Only trusted verifier may call. Verifier must fetch fresh GitHub evidence.

        No merge command is exposed. We check the same generation/head after I/O
        and record completion only if exact candidate and post-merge gates passed.
        """
        with self.transaction() as conn:
            self._check_registry(conn)
            row=conn.execute("SELECT * FROM attempt WHERE task=? AND generation=?",(task,generation)).fetchone()
            if row is None or row['status']!='submitted':
                raise Denied("not a submitted candidate")
            snapshot={k:row[k] for k in ('task','generation','worker','base_sha','branch','head_sha','pr','owned')}
        # No DB transaction while GitHub network calls run.
        evidence=verifier(snapshot)
        if not isinstance(evidence,dict) or evidence.get('head_sha')!=snapshot['head_sha'] or evidence.get('pr')!=snapshot['pr'] or not SHA.fullmatch(evidence.get('merge_sha','')) or evidence.get('post_merge_ci')!='success' or evidence.get('candidate_ci')!='success' or not evidence.get('reviewers') or not evidence.get('ancestor_verified'):
            raise Denied("incomplete independent integration evidence")
        with self.transaction() as conn:
            self._check_registry(conn)
            row=conn.execute("SELECT * FROM attempt WHERE task=? AND generation=?",(task,generation)).fetchone()
            if row is None or row['status']!='submitted' or any(row[k]!=v for k,v in snapshot.items()):
                raise Denied("candidate changed during verification")
            conn.execute("UPDATE attempt SET status='completed',evidence=? WHERE task=? AND generation=?",(json.dumps(evidence,sort_keys=True),task,generation))
            self._event(conn,'completed',task,generation,evidence)
            return evidence


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root',type=Path,default=Path(__file__).resolve().parents[2])
    parser.add_argument('--db',type=Path)
    parser.add_argument('--capacity',type=int,default=12)
    sub=parser.add_subparsers(dest='cmd',required=True)
    sub.add_parser('validate')
    plan=sub.add_parser('plan');plan.add_argument('--capability',action='append',default=[])
    sub.add_parser('status')
    claim=sub.add_parser('claim');claim.add_argument('--capability',action='append',default=[]);claim.add_argument('--base',required=True);claim.add_argument('--ttl',type=int,default=900);claim.add_argument('--apply',action='store_true')
    for action in ('pause','resume'):
        p=sub.add_parser(action);p.add_argument('--reason',required=True);p.add_argument('--apply',action='store_true')
    args=parser.parse_args()
    registry=load(args.root)
    if args.cmd=='validate':
        from collections import Counter
        out={'revision':registry.revision,'tasks':len(registry.tasks),'states':dict(Counter(t['status'] for t in registry.tasks.values())),'dependency_graph':'valid'}
    elif args.cmd=='claim' and not args.apply:
        # Dry run never creates a DB or lease. Status-only candidate count excludes
        # runtime lock state unless the trusted host explicitly initializes it.
        out={'dry_run':True,'warning':'No claim made. Use plan with a controller DB for actual eligibility.'}
    else:
        if not args.db:
            parser.error('--db required on trusted controller host')
        controller=Controller(args.db,registry,capacity=args.capacity)
        if args.cmd=='plan':out={'eligible':controller.plan(args.capability)}
        elif args.cmd=='status':out=controller.inspect()
        elif args.cmd=='claim':out=controller.claim(args.capability,args.base,ttl=args.ttl)
        else:
            if not args.apply:parser.error('--apply required for pause/resume')
            getattr(controller,args.cmd)(args.reason);out={'state':args.cmd}
    print(json.dumps(out,indent=2,sort_keys=True))

if __name__=='__main__':
    main()
