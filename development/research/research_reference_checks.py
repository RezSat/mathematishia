"""Offline research fixture generation and validation; never imports Mathematishia.
Expected keys from exact identities / independent enumeration; observed via SymPy or SciPy.
Public research cases, NOT held-out acceptance or production code. Deterministic, no network.
"""
import json, platform, inspect, time
from pathlib import Path
from fractions import Fraction as Q
import sympy as s
import scipy, scipy.stats as st
import mpmath
x,y,t=s.symbols('x y t', real=True)
z=s.symbols('z')
rows=[]; probes=[]
def rec(topic, inp, expected, observed, equal=None, note=''):
    passed=bool(expected==observed if equal is None else equal)
    rows.append(dict(id=f'RF2-{len(rows)+1:03}',topic=topic,input=inp,expected=str(expected),observed=str(observed),pass_=passed,method=note))
def probe(name, expr, call, expected, predicate, note):
    a=time.perf_counter()
    try:
        out=call(); ok=bool(predicate(out)); error=None
    except Exception as e: out=None;ok=False;error=repr(e)
    probes.append(dict(name=name,input=expr,expected=expected,observed=str(out),passed=ok,error=error,elapsed_ms=round((time.perf_counter()-a)*1000,3),notes=note))
for n in range(1,13):
    a,b,c,d=n-7,n+1,2*n-9,n+3
    q=Q(a,b)+Q(c,d); r=s.Rational(a,b)+s.Rational(c,d)
    rec('rational arithmetic',f'{a}/{b}+{c}/{d}',q,r,Q(int(r.p),int(r.q))==q,note='Python Fraction vs SymPy Rational')
    q=Q(a,b)*Q(c,d);r=s.Rational(a,b)*s.Rational(c,d)
    rec('rational multiplication',f'{a}/{b}*{c}/{d}',q,r,Q(int(r.p),int(r.q))==q,note='Python Fraction vs SymPy Rational')
    p=(x-a)*(x-b); p=s.expand(p)
    rec('polynomial roots',str(p),s.FiniteSet(a,b),s.solveset(p,x,domain=s.S.Reals),note='constructed factored roots vs solveset')
    p=(x-a)**2*(x-b); p=s.expand(p); obs=s.roots(p,x)
    rec('multiplicity',str(p),{a:2,b:1},obs,obs=={a:2,b:1},note='constructed roots vs roots')
    p=(x-a)*(x-b)*(x-c); q=x-a
    rec('polynomial division',f'({s.expand(p)})/({q})',s.expand((x-b)*(x-c)),s.div(s.expand(p),q,x)[0],note='constructed quotient vs division')
    p=x**(n+1)+a*x**2+b
    expect=(n+1)*x**n+2*a*x
    rec('derivative',str(p),expect,s.diff(p,x),note='monomial rule vs diff')
    p=x**n+a*x; expected=Q(1,n+1)+Q(a,2)
    obs=s.integrate(p,(x,0,1));rec('definite integral',str(p),expected,obs,Q(int(obs.p),int(obs.q))==expected,note='closed form vs integrate')
    aa=Q(a,b);dd=Q(c,d); expected=sum((aa+i*dd for i in range(n)),Q(0)); obs=n*(2*s.Rational(a,b)+(n-1)*s.Rational(c,d))/2
    rec('arithmetic sequence',f'a={aa},d={dd},n={n}',expected,obs,Q(int(obs.p),int(obs.q))==expected,note='direct enumeration vs formula')
    rr=Q((n%5)-2,2); expected=sum((aa*rr**i for i in range(n)),Q(0));r=s.Rational(rr.numerator,rr.denominator);obs=n*s.Rational(a,b) if r==1 else s.Rational(a,b)*(1-r**n)/(1-r)
    rec('geometric sequence',f'a={aa},r={rr},n={n}',expected,obs,Q(int(obs.p),int(obs.q))==expected,note='direct enumeration vs closed form')
    M=s.Matrix([[a,b],[c,d]]); rec('determinant',str(M),a*d-b*c,M.det(),note='2x2 expansion vs Matrix.det')
    M=s.Matrix([[1,n],[0,2]]);rec('matrix inverse',str(M),s.Matrix([[1,-s.Rational(n,2)],[0,s.Rational(1,2)]]),M.inv(),note='triangular inverse by hand vs Matrix.inv')
    p=Q(n,13); k=n%5; N=5; import math
    expected=math.comb(N,k)*p**k*(1-p)**(N-k); obs=st.binom.pmf(k,N,float(p))
    rec('binomial probability',f'N={N},p={p},k={k}',expected,obs,abs(float(expected)-obs)<1e-13,note='exact combinatorics vs SciPy numerical; tolerance only')
    q=Q(n,100);cash=1000; expected=sum((Q(cash)/(1+q)**j for j in range(1,6)),Q(0));obs=Q(cash)*(1-(1+q)**-5)/q
    rec('annuity present value',f'payment=1000,i={q},n=5',expected,obs,note='direct discounted cashflow vs formula')
    # Two distinct poles, exact derivative identity on punctured real domain.
    p=s.Rational(a,b)/(x-n)+s.Rational(c,d)/(x+n)
    obs=s.apart(s.together(p),x);rec('partial fractions',str(s.together(p)),p,obs,s.cancel(obs-p)==0,note='constructed residues vs apart; poles ±n retained externally')
    # Exact signed orientation, independent determinant API.
    points=[(0,0),(n,a),(b,c)]; expect=n*c-a*b;obs=s.Matrix([[1,0,0],[1,n,a],[1,b,c]]).det()
    rec('geometry orientation',str(points),expect,obs,note='cross product vs homogeneous determinant')
# Deliberate adversarial / boundary probes, not hidden cases.
probe('cancellation_hole','(x²−1)/(x−1)',lambda:s.cancel((x*x-1)/(x-1)),'x+1, but source excludes x=1',lambda r:r==x+1,'Simplification alone loses hole; not a Mathematishia bug claim.')
probe('real_principal_sqrt','sqrt(x²), x real',lambda:s.sqrt(x*x),'Abs(x)',lambda r:r==s.Abs(x),'Real branch.')
probe('complex_principal_sqrt','sqrt(z²), z complex',lambda:s.sqrt(z*z),'not unconditional z',lambda r:r!=z,'Complex principal branch.')
probe('periodic_sine','sin(x)=0 over R',lambda:s.solveset(s.sin(x),x,s.S.Reals),'integer multiples of pi; union may be redundant',lambda r:all(r.contains(k*s.pi)==True for k in range(-4,5)) and r.contains(s.pi/2)==False,'Finite membership tests, not proof of completeness.')
probe('excluded_root','(x²−1)/(x−1)=0',lambda:s.solveset((x*x-1)/(x-1),x,s.S.Reals),'{-1}',lambda r:r==s.FiniteSet(-1),'Source expression un-cancelled.')
probe('inequality_hole','(x−1)/(x+1)>0',lambda:s.solve_univariate_inequality((x-1)/(x+1)>0,x,relational=False),'(-∞,-1) U (1,∞)',lambda r:r==s.Union(s.Interval.open(-s.oo,-1),s.Interval.open(1,s.oo)),'Exact sets.')
probe('algebraic_minpoly','sqrt(2)+sqrt(3)',lambda:s.minpoly(s.sqrt(2)+s.sqrt(3),z),'z^4−10z²+1',lambda r:r==z**4-10*z*z+1,'Derived by twice squaring; embedding separate.')
probe('real_isolation','z³−z−1',lambda:s.Poly(z**3-z-1,z).intervals(eps=s.Rational(1,100)),'one real root in (1,2)',lambda r:len(r)==1 and 1<=r[0][0][0]<r[0][0][1]<=2 and r[0][1]==1,'Count and coarse bounds only.')
probe('groebner','x+y−1, x−y',lambda:s.groebner([x+y-1,x-y],x,y,order='lex'),'2x−1,2y−1 up to monic scale',lambda r:[s.Poly(v,x,y,domain=s.QQ).monic().as_expr() for v in r]==[x-s.Rational(1,2),y-s.Rational(1,2)],'Linear system independently solved.')
probe('finite_field','z⁴+z²+1 mod 2',lambda:s.factor_list(z**4+z**2+1,modulus=2),'(z²+z+1)²',lambda r:r==(1,[(z*z+z+1,2)]),'Characteristic two square.')
probe('rational_integral','1/(x²−1)',lambda:s.integrate(1/(x*x-1),x),'derivative 1/(x²−1) on components',lambda r:s.cancel(s.diff(r,x)-1/(x*x-1))==0,'Formal derivative only; real branch/constant must be checked separately.')
probe('improper_integral','∫₁∞ x⁻² dx',lambda:s.integrate(x**-2,(x,1,s.oo)),'1',lambda r:r==1,'Exact convergent improper integral.')
probe('divergent_integral','∫₁∞ dx/x',lambda:s.integrate(1/x,(x,1,s.oo)),'+∞',lambda r:r==s.oo,'Divergent, not a finite value.')
probe('limit_hole','lim x→1 (x²−1)/(x−1)',lambda:s.limit((x*x-1)/(x-1),x,1),'2',lambda r:r==2,'Limit distinct from evaluation.')
probe('series','exp(x) around 0 to order 5',lambda:s.series(s.exp(x),x,0,5),'1+x+x²/2+x³/6+x⁴/24+O(x⁵)',lambda r:r.removeO()==sum(x**k/s.factorial(k) for k in range(5)) and r.getO()==s.Order(x**5),'Formal truncation, not numeric error bound.')
probe('laplace','exp(−2t)',lambda:s.laplace_transform(s.exp(-2*t),t,z),'1/(z+2), Re(z)>−2',lambda r:r[0]==1/(z+2) and r[1]==-2,'Transform includes half-plane.')
f=s.Function('f')
probe('ode','f′=2f, f(0)=3',lambda:s.dsolve(s.Eq(s.diff(f(x),x),2*f(x)),f(x),ics={f(0):3}),'3 exp(2x)',lambda r:r.rhs==3*s.exp(2*x),'IVP; coefficient globally continuous.')
probe('eigen','[[2,1],[0,2]]',lambda:s.Matrix([[2,1],[0,2]]).eigenvects(),'algebraic multiplicity 2, geometric 1',lambda r:len(r)==1 and r[0][0]==2 and r[0][1]==2 and len(r[0][2])==1,'Defective matrix.')
probe('numerical_tail','P(Z>8)',lambda:st.norm.sf(8),'positive ≈ 6.22096e−16',lambda r:abs(r-6.22096057427178e-16)<1e-28,'Numerical reference only; not a certified enclosure.')
probe('gamma','Gamma(5/2)',lambda:s.gamma(s.Rational(5,2)),'3sqrt(pi)/4',lambda r:r==3*s.sqrt(s.pi)/4,'Recurrence and Gamma(1/2).')
probe('conditional_set','cos(x)=x over R',lambda:s.solveset(s.cos(x)-x,x,s.S.Reals),'unresolved ConditionSet acceptable',lambda r:isinstance(r,s.ConditionSet),'Expected behavior for pinned SymPy, not mathematical nonexistence.')
probe('zero_polynomial','0=0 over R',lambda:s.solveset(0,x,s.S.Reals),'R',lambda r:r==s.S.Reals,'All-domain solution.')
probe('no_root_real','x²+1=0 over R',lambda:s.solveset(x*x+1,x,s.S.Reals),'empty',lambda r:r==s.S.EmptySet,'Not unsupported.')
probe('complex_roots','z²+1=0 over C',lambda:s.solveset(z*z+1,z,s.S.Complexes),'{−i,i}',lambda r:r==s.FiniteSet(-s.I,s.I),'Exact complex set.')
probe('singular_matrix','[[1,2],[2,4]]',lambda:s.Matrix([[1,2],[2,4]]).rank(),'1',lambda r:r==1,'Degeneracy.')
meta={'python':platform.python_version(),'sympy':s.__version__,'scipy':scipy.__version__,'mpmath':mpmath.__version__,'environment':'offline sandbox; no Mathematishia runtime','source_paths':{n:str(Path(inspect.getsourcefile(v)).relative_to(Path(s.__file__).parent)) for n,v in [('Poly',s.Poly),('groebner',s.groebner),('solveset',s.solveset),('integrate',s.integrate),('dsolve',s.dsolve),('Matrix',s.Matrix)]}}
Path('research_reference_results.json').write_text(json.dumps(dict(metadata=meta,passed=sum(r['pass_'] for r in rows),total=len(rows),cases=rows),indent=2,ensure_ascii=False)+'\n')
Path('competitor_probes.json').write_text(json.dumps(dict(metadata=meta,passed=sum(r['passed'] for r in probes),total=len(probes),cases=probes),indent=2,ensure_ascii=False)+'\n')
print('fixture',sum(r['pass_'] for r in rows),len(rows),'probes',sum(r['passed'] for r in probes),len(probes))
for r in rows:
    if not r['pass_']: print('FAIL',r)
for r in probes:
    if not r['passed']:print('FAIL probe',r)
