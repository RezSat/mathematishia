# Open research register
This is a deliberately incomplete tranche. No category below is marked universally complete. Prioritize evidence depth over document count.

| Gap | Scope | Next concrete research action | Blocks |
|---|---|---|---|
| G-001 | Repository full tree and moving baseline | Re-fetch main; retrieve recursive tree and complete pinned source; compare 9869296→latest, PR159–178 and subsequent, inspect actual new modules, exact CI and tests; reconcile stale docs | All implementation claims |
| G-002 | Actual test execution | Authorized isolated Rust host/runner; checkout pinned SHA, cargo test locked; capture logs and compare independent keys; no engine tests executed in tranche 1 | Independently verified capability status |
| G-003 | Provenance and condition semantics | Audit all constructor and legacy callers, typed conditions, branch contracts, substitution and assumption contradictions; inspect #41/#173; research logic and partial functions | Algebra, solving, calculus, teaching |
| G-004 | Generic numeric/algebraic representations | Full algebraic number/root embedding, interval balls, branch cuts, exact constants, finite extensions; benchmark candidate libraries; verify rounding | General roots, advanced algebra, numerics |
| G-005 | Factorization/Gröbner | Dedicated nonmonic modular factorization/LLL, finite field DDF/EDF, F4/F5/FGLM, resultants, elimination, certificate complexity | Nonlinear systems and integration |
| G-006 | General equations | CAD, nonlinear systems, complex roots, Diophantine, transcendental and parametric constraints; audit exact source-domain solution verifier | Broad solver |
| G-007 | General trig | Exact inverse-angle representation, complete interval comparison and complex branches; inspect #166 and latest #150 | Trig completeness |
| G-008 | Integration/limits | Deep rational Hermite/LRT/Rothstein–Trager, Risch towers, analytic series, improper integrals; inspect #169 new partial-fraction file and verifier | Calculus |
| G-009 | Multivariate | Region decomposition, Jacobian hypotheses, vector integral theorems, constrained optimization; authoritative textbook citations | Multivariate calculus |
| G-010 | Series/transforms | Symbolic summation, recurrences, convergence proof, Laplace/Fourier/distributions, DLMF special-function algorithms | Series, ODE, applied |
| G-011 | ODE/PDE | Exact nonlinear/linear systems, IVP/BVP, numerical stiffness and certified solvers, limited PDE scopes | Differential equations |
| G-012 | Linear algebra | Fraction-free/modular/symbolic matrix algorithms, algebraic eigenspaces, numerical stability, sparse/tensors | Geometry, statistics, optimization |
| G-013 | Geometry | Robust predicates, construction proofs, exact geometry and meshing, degeneracies | Visualization and geometry |
| G-014 | Probability/stats | Distribution algorithms/CDF/tails, inference assumptions, GLM, regression, estimation, test oracle literature | Applied statistics |
| G-015 | Advanced math | Number theory/abstract algebra/logical proof/complex analysis/discrete subsystems with dedicated papers | Research-level CAS |
| G-016 | Applied domains | Units, financial/actuarial, mechanics, OR, word-problem model contracts and verified examples | Applied problem solving |
| G-017 | Numerical methods | Directed rounding, interval root count, quadrature, precision policies, stability, certified error, benchmark | Numeric public API |
| G-018 | Teaching | Full verifier audit, teacher-reviewed trace and alternatives benchmark, hint/answer checks; #155/#157/PR170/176 | Educational release |
| G-019 | Input/output | Full grammar and wire audit, LaTeX and Unicode, natural ambiguity, image input and datasets/terms | Public interface |
| G-020 | Plotting | Certified discontinuities, adaptive bounds/implicit curves, 3D, geometry | Graphing |
| G-021 | Competitor matrix | Individual operation-level capabilities, source trees/licenses, run versioned probes, document unknown proprietary internals, performance | Comparison and priorities |
| G-022 | Test corpus | Audit 170/292/126 and new #167 fixtures, overlap and independent keys, held-out ownership, actual latency and outcome categories | Correctness claims |
| G-023 | Rust dependencies | Full Cargo.lock and license/advisory/feature audit; candidate benchmarks and platform/FFI decisions | Dependency selection |
| G-024 | Security/license | Legal review, CI rulesets, secret scope, provider data policies, dataset licenses, attack surface | Scale/release |
| G-025 | Worker infrastructure | Verify live supported OpenCode account quota/free providers, automation/product tools, GitHub limits and actual host, design experiment for 12/20 | Autonomous development |
| G-026 | Release | Inspect tags/releases/registries/CI workflows, schema/version/MSRV, trusted publish policy | Distribution |
| G-027 | Research sources | Read original papers/books (not just indexes/abstracts), validate bibliographic detail/sections and add precise citations per algorithm; deepen 30-point fields | All mature task specs |

Recommended sequence G-001/G-002/G-003/G-004/G-022 first; G-005/G-006/G-008 next, with competitor and infrastructure work parallel. Do not recreate the tranche-1 documents; amend with evidence, separate new dossiers when detailed. No task assignment or implementation change authorized by this register.

## Tranche 2 dispositions (original gap IDs retained)
| Gap | Research progress | Residual blocker / gate |
|---|---|---|
| G-001 | Full recursive inventory, exact comparison and selected pinned source verified | Remaining source/call-site coverage and moving main |
| G-002 | Existing exact-head CI and selected actual logs inspected | Independent authorized Rust host and execution |
| G-003 | Deep partial-function, provenance, substitution, logic contracts | Audit all public callers and decide A-002; raw Expr hazard not proven CLI defect |
| G-004 | Real/complex algebraic and interval dossiers | Prove complete embedding/isolation and test backend |
| G-005 | DDF/EDF, modular factoring, F4/F5/FGLM dossiers | Advanced full proofs and experiments |
| G-006 | CAD and inverse-angle/Diophantine approaches | General CAD and mixed transcendental completeness |
| G-007 | Real/complex periodic-family rules and range checks | Exact inverse-angle comparisons and broad public coverage |
| G-008 | Repeated-pole, Hermite, RT/LRT and Risch research | General differential-field integrability/branch proofs |
| G-009 | Multivariate derivatives, regions, coordinate changes, optimization | General region and topology algorithms |
| G-010 | Hypergeometric, series, transforms and special-function methods | Complete convergence and certified special-function algorithms |
| G-011 | Symbolic ODE classes, IVP/PDE scope and validated numerical blocks | Stiff validated ODE, general PDE and completeness review |
| G-012 | Bareiss, rank, eigen and numerical decompositions | Sparse/tensor, backend verification and performance |
| G-013 | Exact geometric predicates and degeneracy methods | Mesh/topology and symbolic geometric theorem proof |
| G-014 | Distribution/tail/inference/regression contracts and numerical probes | Certified tails, GLM and statistical validation breadth |
| G-015 | Integer systems, finite groups, modular and graph methods | Broader complex/abstract algebra and number theory |
| G-016 | Units, finance, mechanics and LP | Broader actuarial models and interpretation benchmarks |
| G-017 | Interval, elementary function and numerical proof dossiers | Actual rounding backend, stability/performance benchmarks |
| G-018 | Source-bound proof DAG, hints/answer checking, coverage metrics | Teacher-reviewed corpus and full existing verifier audit |
| G-019 | Grammar, AST and wire/image input contracts | Full parser/serializer fuzzing and image dataset terms |
| G-020 | Certified sampling, discontinuity/implicit/3D scope | Exact topology and actual plotting performance |
| G-021 | Operation-level docs for 13 systems; 25 local probes | Other competitor execution/license/source audits |
| G-022 | v2 corpus independently counted; 180 examples and 25 probes added | Independent Rust and truly hidden representative acceptance suite |
| G-023 | Pinned lock screening and documented candidate APIs | Exact licenses, features, advisories, platforms and benchmarks |
| G-024 | Active ruleset, threat model and least privilege | Security audit, legal review, protected reviewer gate |
| G-025 | Current docs and precise lease/fencing protocol | Live provider/account limits, 12/20 worker experiment |
| G-026 | Release API empty and distribution design | Actual release/registry process, platform and signing evidence |
| G-027 | 51 new external records and 5 repo records, mathematical dossiers | Complete primary text verification, 30-point audit |

No whole gap is closed merely because research material exists; inventory retrieval subproblem completed. Remaining gates are primarily empirical verification or specialized theorem review, not a reason to repeat the entire programme.

Final observation (40): G-022 target of 150/50 regression rows met; remaining independent acceptance/representative benchmark gate is distinct. G-004, G-008, G-013 have new bounded implementation increments. Don't repeat completed work. G-001 final delta inspected, full baseline remains pinned.
