"""Verify exact research bytes against transfer and original manifests."""
from pathlib import Path
import hashlib, json, argparse

def verify(root):
    dev=root/'development'; imported=json.loads((dev/'research-import-manifest.json').read_text())['files'];expected=set()
    for e in imported:
        name=e['name']
        if Path(name).name!=name or name in expected:raise ValueError('unsafe or duplicate manifest name')
        expected.add(name)
        path=dev/'coordinator/MASTER_DIRECTIVE.txt' if name=='MASTER_DIRECTIVE.txt' else dev/'research'/name
        if path.is_symlink() or not path.is_file():raise ValueError(f'missing regular file {name}')
        b=path.read_bytes();gh=hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
        if len(b)!=e['bytes'] or hashlib.sha256(b).hexdigest()!=e['sha256'] or gh!=e['git_blob']:raise ValueError(f'hash mismatch {name}')
    files={p.name for p in (dev/'research').iterdir()}
    if files!=expected-{'MASTER_DIRECTIVE.txt'}:raise ValueError('research inventory mismatch')
    if len(files)!=55 or len(expected)!=56:raise ValueError('unexpected original inventory')
    return {'research_files':len(files),'master_directive':True,'hash_matches':len(expected)}
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--root',type=Path,default=Path(__file__).resolve().parents[2]);a=p.parse_args();print(json.dumps(verify(a.root),indent=2))
