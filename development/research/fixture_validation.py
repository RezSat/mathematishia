"""Independent exact-arithmetic research checks. No CAS or Mathematishia invocation.
Run: python fixture_validation.py. Writes deterministic fixture and result JSON.
Expected values are hand-derived constants, not captured from the engine.
"""
from fractions import Fraction as Q
from pathlib import Path
from math import comb
import json
P=Path(__file__).resolve().parent
cases=[]
def check(id,alg,problem,expected,actual):
    def enc(x):
        if isinstance(x,(tuple,list)): return [enc(t) for t in x]
        return str(x)
    cases.append(dict(id=id,algorithm=alg,problem=problem,expected=enc(expected),computed=enc(actual),passed=expected==actual))
def ev(p,x): return sum((Q(c)*x**i for i,c in enumerate(p)),Q(0))
def mul(p,q):
    out=[Q(0)]*(len(p)+len(q)-1)
    for i,a in enumerate(p):
        for j,b in enumerate(q):out[i+j]+=a*b
    return out
def diff(p):return [i*p[i] for i in range(1,len(p))]
def matmul(a,b):return [[sum(x*y for x,y in zip(r,c)) for c in zip(*b)] for r in a]
check('K-001','ALG-001','1/6+1/15',Q(7,30),Q(1,6)+Q(1,15))
check('K-002','ALG-003','sqrt(8)^2 equals (2sqrt(2))^2',8,2**2*2)
check('K-003','ALG-005','(x-1)(x+1) polynomial ascending coefficients',[-1,0,1],mul([-1,1],[1,1]))
check('K-004','ALG-006','Hensel root of x²-2 mod 49 at 10',0,(10**2-2)%49)
check('K-005','ALG-009','roots -2,3 of x²-x-6', [0,0],[ev([-6,-1,1],r) for r in [-2,3]])
check('K-006','ALG-009','recompose quadratic from roots -2,3',[-6,-1,1],mul([2,1],[-3,1]))
# For x²-2, Sturm sequence x²-2,2x,2; count roots on [-2,2].
def variations(s):
    s=[v for v in s if v];return sum(a*b<0 for a,b in zip(s,s[1:]))
seq=[[-2,0,1],[0,2],[2]]
check('K-007','ALG-007','Sturm count x²-2 on (-2,2) with provided sequence',2,variations([ev(p,-2) for p in seq])-variations([ev(p,2) for p in seq]))
check('K-008','ALG-010','sign samples of (x-1)(x+1) at -2,0,2',[3,-1,3],[ev([-1,0,1],x) for x in [-2,0,2]])
check('K-009','ALG-013','derivative coefficients of 3x³-2x+5',[-2,0,9],diff([5,-2,0,3]))
check('K-010','ALG-016','1/(x²-1): numerator recomposition for residues -1/2,+1/2 at -1,+1', [1,0],[Q(-1,2)*(-1)+Q(1,2)*1,Q(-1,2)+Q(1,2)])
check('K-011','ALG-020','AP 3,7,11,15,19 sum',55,sum(3+4*k for k in range(5)))
check('K-012','ALG-020','GP 2,6,18,54,162 sum',242,sum(2*3**k for k in range(5)))
check('K-013','ALG-023','Beta(2,3) via polynomial integral ∫(x-2x²+x³)',Q(1,12),Q(1,2)-Q(2,3)+Q(1,4))
check('K-014','ALG-026','det [[2,1],[1,3]]',5,2*3-1*1)
check('K-015','ALG-026','inverse product [[2,1],[1,3]] with inverse [[3,-1],[-1,2]]/5',[[1,0],[0,1]],matmul([[2,1],[1,3]],[[Q(3,5),Q(-1,5)],[Q(-1,5),Q(2,5)]]))
check('K-016','ALG-029','dot [1,2,3] and [4,-1,2]',8,sum(a*b for a,b in zip([1,2,3],[4,-1,2])))
a,b=[1,2,3],[4,-1,2];check('K-017','ALG-029','cross [1,2,3] and [4,-1,2]',[7,10,-9],[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]])
ps=[comb(4,k)*Q(1,3)**k*Q(2,3)**(4-k) for k in range(5)]
check('K-018','ALG-031','binomial n=4 p=1/3 total probability',1,sum(ps))
check('K-019','ALG-031','binomial n=4 p=1/3 variance',Q(8,9),sum(k*k*v for k,v in enumerate(ps))-sum(k*v for k,v in enumerate(ps))**2)
check('K-020','ALG-032','sample variance of [1,2,3]',1,sum((x-Q(2))**2 for x in [1,2,3])/2)
check('K-021','ALG-033','CRT x=23 mod 3,5,7',[2,3,2],[23%m for m in [3,5,7]])
check('K-022','ALG-035','IRR discount roots of -100+230v-132v²', [0,0],[ev([-100,230,-132],v) for v in [Q(10,11),Q(5,6)]])
check('K-023','ALG-036','primal and dual LP objectives at (2,2) and (2,1)',[10,10],[3*2+2*2,4*2+2*1])
check('K-024','ALG-039','Simpson exact integral x³ over [0,2]',4,Q(2,6)*(0+4*1+8))
check('K-025','ALG-035','1 km/2h in m/s',Q(5,36),Q(1000,7200))
fixture=[{k:v for k,v in c.items() if k not in ('computed','passed')} for c in cases]
(P/'independent_fixtures.json').write_text(json.dumps({'scope':'Exact reference calculations only; not engine or complete theorem verification','fixtures':fixture},indent=2)+'\n')
(P/'fixture_validation_results.json').write_text(json.dumps({'total':len(cases),'passed':sum(c['passed'] for c in cases),'failed':sum(not c['passed'] for c in cases),'cases':cases},indent=2)+'\n')
print(f'{sum(c["passed"] for c in cases)}/{len(cases)} independent reference calculations passed')
assert all(c['passed'] for c in cases)
