# Competitor survey — documented capabilities, tranche 1
Evidence codes: D = product/docs explicitly document capability, B = documented specialist/bounded emphasis, ? = not established from retrieved material; not absence. No competitor was executed or benchmarked. License column is source-backed where available, otherwise pending verification. Do not infer proprietary internal algorithms from outputs. Sources S-01–S-14 and S-28 in source_registry.json.

| System | Mathematical scope established so far | Architecture and interface | Education / visualization | License or access concern |
|---|---|---|---|---|
| Symbolab | Algebra, calculus, matrices, series tests, geometry, financial and word-problem calculators | Hosted input/solution service; internals unknown | Steps, practice, worksheets, graphing, solution check documented | Proprietary service; terms, access and corpus reuse pending |
| SymPy | Set-based solving, polynomial algebra, calculus, matrices, ODE, mechanics | Pure Python library; symbolic and specialized polynomial modules; domain-aware set-valued solver docs | Printing/tutorials; specific manual integration steps research pending | BSD-style license to verify pinned LICENSE, source S-01/S-02/S-40/S-14 |
| WolframAlpha | Broad math incl algebra, calculus, geometry, number theory, statistics | Computation plus curated knowledge, language interpretation and presentation; not equivalent to standalone CAS | Problem generator, plots and web results; exact step entitlements pending | Proprietary service; no internal algorithm assumptions |
| Mathematica/Wolfram Language | D, Integrate, Reduce, symbolic computations; more functions pending detailed survey | Language and notebook, documented computational interfaces | Notebook-based exploration; step parity not assumed | Proprietary product; exact terms pending |
| SageMath | Broad math via reference manual and packages; interfaces to external systems | Unified Python-facing environment including specialized libraries; contrast with native-Rust requirement | Notebook/CLI; teaching trace not established | Distribution GPLv3 per license page; constituent licenses differ |
| GeoGebra | Symbolic CAS and numerical computations; equation manipulations | CAS View alongside dynamic mathematical views | Dynamic graphics/interactive geometry are central; step scope pending | Source plus product/material licensing distinguished; noncommercial product conditions |
| Maxima | Differentiation, integration, Taylor/Laplace, ODE, vectors, matrices/tensors, plots | Source-available CAS, Lisp family (architecture source audit pending) | Plotting documented; full student traces unknown | GPL |
| Giac/Xcas | Symbolic computing, exact/approx ODE solving | C++ Giac kernel, Xcas interface, CLI; web integrations | Graphics and interactive LaTeX/HTML tooling | GPLv3; alternative commercial licensing available from authors |
| FriCAS | Advanced CAS, symbolic integration research lead | Fork of Axiom; strongly typed SPAD algebra library | Interactive computation; educational trace unknown | Modified BSD / repo BSD-3-Clause listing; confirm file-level licenses |
| PARI/GP | Number theory, elliptic curves, modular forms, L-functions, polynomials, series, matrices, numerical summation/integration | C library, GP shell and scripting, partial GP-to-C compiler | Interactive shell, not documented as a pedagogical step system | GPLv2+ per homepage |
| FLINT | Integer/rational/finite-field polynomial and matrix arithmetic, general rings, ball arithmetic modules | C low-level library; dense/sparse representations, domain-generic API, threading docs | Not an educational front end | LGPLv3+ per docs |
| Singular | Polynomial ideals/modules/matrices, commutative/noncommutative algebra, algebraic geometry | Specialist CAS, ring-oriented objects; detailed source audit pending | Teaching trace not established | Open source; exact package license to verify |
| Maple | General CAS; student packages for undergraduate mathematics, computation/visualization | Proprietary engine, worksheet/command interface; algorithm choices not inferred | Interactive tutors, step-oriented learning resources | Proprietary, reuse terms pending |

## Capability matrix (initial screening)
A=algebra/polynomials; E=equations; C=calculus; L=linear algebra; O=ODE; S=series/transforms; G=geometry/graphics; N=number theory; P=probability/statistics; T=teaching/practice; U=applied/units/word problems; X=exact/certified numeric specialist. D does not imply all variants or proof certificates.

|System|A|E|C|L|O|S|G|N|P|T|U|X|
|---|---|---|---|---|---|---|---|---|---|---|---|---|
|Symbolab|D|D|D|D|?|D|D|?|?|D|D|?|
|SymPy|D|D|D|D|D|?|?|?|?|?|D|?|
|WolframAlpha|D|D|D|D|D|?|D|D|D|D|D|?|
|Mathematica|D|D|D|?|?|?|?|?|?|?|?|?|
|SageMath|D|?|?|?|?|?|?|D|?|?|?|?|
|GeoGebra|D|D|?|?|?|?|D|?|?|?|?|?|
|Maxima|D|D|D|D|D|D|D|?|?|?|?|?|
|Giac/Xcas|D|?|?|?|D|?|D|?|?|?|?|?|
|FriCAS|D|?|?|?|?|?|?|?|?|?|?|?|
|PARI/GP|D|?|B|D|?|D|?|D|?|?|?|B|
|FLINT|D|?|?|D|?|D|?|D|?|?|?|D|
|Singular|D|?|?|D|?|?|B|?|?|?|?|?|
|Maple|D|D|D|D|D|?|D|?|D|D|?|?|

This intentionally conservative matrix reflects retrieved sources, not comprehensive coverage. Each D should later expand to operation-level rows, exact/approx/domain/step/limit dimensions and reproducible probes. See capability_matrix.json for matching metadata.

## What to learn from each, without source copying
- Symbolab and Maple: separate classroom methods from computational strategy, show genuine transformations, preserve alternatives and classify practice difficulties. Do not reverse-engineer proprietary code or scrape restricted solutions.
- SymPy: examine `solveset`, condition sets, polynomial domain dispatch and its documented distinction between integration routes. A mathematical answer set is not just a list. Use pinned offline reference in independent tests; validate domain conventions first.
- Wolfram Language: examine explicit domain `Reduce`, unevaluated output, assumptions, branch-aware special functions and algebraic `Root` representation. No claims about exact internal algorithm without documents.
- WolframAlpha: linguistic parsing, presentation and factual knowledge are separate concerns. Building a knowledgebase is not necessary for a native symbolic kernel.
- Sage: orchestration and multiple representations teach dispatch; do not reproduce external-CAS runtime dependencies. Use as offline oracle only with independent certificate checks.
- GeoGebra/Giac: connect construction constraints to visualization, robust interaction, exact and approximate output separation. Separate license scopes.
- Maxima/FriCAS: study integrator algorithms and typed algebra, not code copying. FriCAS source is a candidate permissive reference after detailed license and provenance review.
- PARI/GP, FLINT, Singular: use algorithmic specialization, coefficient growth management, ring contexts, and documented test/benchmark methodology. No universal performance ranking is supported by the sources.

## Continuation: concrete probe matrix
For every system, record version/platform, input syntax, assumptions, output and completeness independently: rational hole x=1; sqrt(x²) real; x^3−2 all complex roots; x²+1 over R and C; sin x=1/3 complete periodic families; nontrivial rational integral including repeated pole; divergent improper integral; nonlinear ideal {x−y²,y³−1}; rank-deficient affine system; gamma near pole; certified numerical integral; discontinuous plot; actual step records. Test with offline installations where legal, preserve exact source URL and fixture provenance; for proprietary services use permitted manual demonstrations, no large output copying. Record unsupported/timeout separately. Future survey should inspect individual source trees and algorithm papers, performance evidence, release versions and exact licenses. 
