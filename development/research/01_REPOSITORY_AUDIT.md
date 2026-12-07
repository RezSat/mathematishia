# Repository audit — tranche 1
Date: 2026-12-05. Default branch `main`; exact SHA `986929633a0b3b98293f43a1802ab6079edac099` (merge PR #163). Repository https://github.com/RezSat/mathematishia. All paths below refer to that SHA unless stated. Source evidence URL template: `https://github.com/RezSat/mathematishia/blob/986929633a0b3b98293f43a1802ab6079edac099/<path>`.

## Evidence standard
Authorized GitHub get-repo, fetch-commit(main), fetch-file, fetch-issue, issue-comments and workflow-run queries succeeded. Source files were retrieved and selected definitions/exports inspected; not every function body or test was reviewed. The sandbox cannot resolve github.com and has no detected cargo executable. No Rust compilation, independent runtime test or competitor execution was performed. GitHub reported push CI run [47500307278](https://github.com/RezSat/mathematishia/actions/runs/47500307278) completed successfully; all seven individual job conclusions were checked and successful; job logs not yet inspected. This is CI evidence, not independent execution. Source exports are not proof of semantics. CAPABILITIES.md and ROADMAP.md are documentation, not independent evidence.

Classification: B = implemented with restrictive bounds; P = partial; I = implemented but insufficiently independently verified; N = not found in inspected exports/docs, absence not yet established across full tree; T = teaching evidence incomplete; H = historical/superseded. No feature promoted to independently verified runtime status in this tranche.

## Findings
| ID | Scope | Status | Source evidence and limitation |
|---|---|---|---|
| F-001 | Immutable expression representation | I | `crates/mathema/src/expr.rs`: `Expr(Arc<ExprNode>)`, integer/rational/symbol/add/mul/pow/unary function; structural Eq/Hash, local normalization. Arc sharing is not global hash-consing. |
| F-002 | Domain provenance | P | `crates/mathema/src/definedness.rs`: `DomainExpression` carries conditions, optional construction domain and external-history flag; `check_construction_domain`, `divide`, `pow`, `rebuild_with_expression`. Plain Expr cannot recover erased conditions. `crates/kernel/src/domain_operations.rs::substitute_domain`, `rewrite_domain_once`; #41 remains open. |
| F-003 | Exact numbers | I | `crates/mathema/src/lib.rs` exports Integer/Rational; `crates/mathema/Cargo.toml` depends on num-bigint 0.4.6 and num-integer 0.1.46; number.rs fetch 404, actual nested module path pending. No arbitrary-precision analytic arithmetic verified. |
| F-004 | Assumptions | B | `crates/kernel/src/assumptions.rs::Assumptions::assess`, `assess_bounded`, `premise_implies`; inspect contradiction completeness before expanding. |
| F-005 | Rational functions | B | `crates/kernel/src/rational_function.rs::RationalFunction` includes `excluded_zero_sets`, `algebraically_equivalent`, `restrict_nonzero`, `differentiate`, `evaluate`. Equality in Q(x) must not imply equality as partial functions. |
| F-006 | Polynomial arithmetic | I | `crates/kernel/src/lib.rs` registers polynomial, poly_division, extended_gcd, square_free, multivariate_polynomial, multivariate_division, expand_polynomial. Detailed body audit pending. |
| F-007 | Rational factorization | P/B | `rational_factorization.rs::RationalFactorization::{factors,unresolved,is_complete}`; coefficient candidate cap 100000, candidates 4096; docs describe bounded quartic and Hensel. `finite_field_factorization.rs` degree 8, candidates 20000, tests `rejects_modified_factor_evidence`, `grid_reconstructs_every_degree_four_binary_polynomial`. Complete general factorization not established. |
| F-008 | Gröbner | B | `groebner.rs::GroebnerCertificate`: basis, representations, generator_reductions, pairs; hard limits include max generators 8 and basis 12; docs say 3 variables, lex order. Check all pair and ideal-equality verifier paths. |
| F-009 | Algebraic fields | B/P | kernel exports CertifiedAlgebraicField, AlgebraicExtensionElement, ExactQuadraticRoot, QuadraticBranch. Docs: degrees 2–8 certified abstract extensions, separate embedded quadratics, no cross-field general arithmetic. |
| F-010 | Root certificates | B/P | `solution_certificates.rs::SolutionSetCertificate` binds left/right, variable, domain, residual, factors, solutions; `verify_solution_set`. Docs say higher cofactors unresolved. |
| F-011 | Real isolation | B | `sturm_count.rs::SturmCountCertificate` sequence/divisions/signs/variations/count; `real_root_isolation.rs::RealRootIsolation` enclosing count and intervals, `verify_real_root_isolation`. Docs restrict to nonzero square-free unrestricted Q[x]. |
| F-012 | Inequalities | B | kernel exports `solve_rational_inequality`, `verify_inequality_result`, interval bounds; docs restrict critical factors to degree 2. #149 open. |
| F-013 | Trig | B | `trigonometry.rs::PiMultiple`, `SpecialAngleCertificate`, `reduced_tick`, `sine_table`, `PeriodicFamily` export; hard input bits 4096, evidence bits 16. General inverse-angle targets not established (#150). |
| F-014 | Limits | B | `limits.rs::RationalLimit`, `LimitFactor`, `AnalyticFiniteLimit` exports. PR #163 merged: shifted rational-point standard limits; `crates/cli/tests/school_strategies.rs::compiled_school_limit_checks_a_shifted_analytic_point`. Radical rationalization outstanding. |
| F-015 | Integration | B/P | `elementary_integration.rs::ElementaryAntiderivative` source, primitive, conditions, slope/intercept, derivative evidence. Exports polynomial/trig/exponential substitution and logarithmic primitive. Guessed logarithmic.rs path 404; locate actual module. #152 partial fractions open. |
| F-016 | Matrices | B | `exact_matrix.rs::ExactMatrix`, `ReducedMatrix`, `LinearSystemSolution`, `verify_matrix_inverse`, `verify_linear_system_vector`; MAX_MATRIX_DIM=16. Symbolic/numeric/eigen operations not established. |
| F-017 | Teaching | P/T | `step_records.rs::StepRecord` index, claim, rule, premises, conditions, evidence; `StepRecords` domain, source_conditions, conclusion. 128 steps, 8192 nodes, 128 tree nodes, 32 conditions, 1e6 work cap. #155, #157 open. Local evidence != full classroom derivation. |
| F-018 | Result protocol | I/P | `problem_result.rs::ProblemRequest`, `ProblemOutcome`, `ExactAnswer`, `ProblemResult`, checked_by, restrictions, steps. README advertises JSON and Python parity; individual dispatch paths require audit. |
| F-019 | Parsing | B | `crates/frontend/src/lib.rs::ParseErrorKind`, tokenizer, advanced/natural/problem/school submodules. 32768 input bytes, 4096 tokens, depth 256, 256 decimal digits; legacy scientific notation refused. PR #161 reversed periodic equations merged. |
| F-020 | Resource ceilings | P | `context.rs::ResourceLimits` nodes/depth/scalar bits/polynomial degree/distribution/work/intermediate bits/symbolic powers/rational conditions. Not OS memory/time isolation. |
| F-021 | CLI/Python | I/P | `crates/cli/src/main.rs` calls run, stdout or stderr/exit 2; `crates/python/src/lib.rs` imports Rust kernel, advanced_operations, checked_results, legacy_parity, real_analysis. Full API parity not verified. |
| F-022 | Corpus | I | `crates/cli/tests/real_world_corpus.rs` includes `tests/problem_corpus/user_questions.tsv`; test compiled_cli_answers_or_honestly_refuses_student_questions. README claims 170 legacy, 292 breadth, 126 held-out; denominator and keys still need audit. |
| F-023 | Series, ODE/PDE, geometry, statistics, numeric certified, plotting, applied | N | No corresponding broad subsystem established from inspected kernel exports. PR #160 and #162 open for bounded sequence and vector increments; do not count as merged. Full tree scan required before declaring missing. |

## CI and history
`.github/workflows/ci.yml` directly inspected: read-only contents permission; on push and pull_request; two Rust jobs Ubuntu/Windows (fmt/check/clippy/test locked all features), four wheel jobs (Linux Python 3.10/3.12, Windows 3.12, macOS 3.12), one Linux Python 3.12 sdist rebuild. Maturin is range-pinned >=1.9.4,<2 in install step. Action tags are version tags, not immutable SHAs; consider hardening. No release workflow inventory obtained. Repo metadata says allow_auto_merge false, merge/squash/rebase allowed; actual branch protection settings not retrieved. #6 describes desired protected PR merge process; do not conflate with settings verification.

## Coordination archaeology (issue bodies fetched 2026-12-05)
#6 open: issue/path ownership, one work branch per issue, shared exports explicitly coordinated, no direct main pushes, all required checks. 141 comments retrieved; latest visible checkpoint 2026-12-04 13:58 SLST at old SHA `17aed1b74e0b92b0a9fd0f935924719143800cda`, run 47099128065, no progress from W01/W02. #41 open: semantics and assumptions, forged provenance. #145 open: historical cloud registry two active slots, target 12, five scheduled tasks cap reported historically (two unrelated, one coordinator, two workers); #146 closed unmerged per registry. Registry body still says old baseline. Do not infer today’s schedule cap or enabled tasks from it. No worker reassignment performed.

| Issue | Topic | State at retrieval |
|---|---|---|
|147|Radical simplification|open|
|148|Quadratics/structured polynomial equations|open|
|149|Higher-degree inequality endpoints|open|
|150|Periodic inverse-angle families|open|
|151|Analytic limits|open; PR163 closed/merged at main|
|152|Partial fraction integration|open|
|153|Sequences|open; PR160 open, exact prefixes only|
|154|Vectors/coordinate geometry|open; PR162 open, inner products only|
|155|Verified teaching records|open|
|156|Natural notation|open; PR161 closed, reversed periodic orientation|
|157|Result rendering/alternative metadata|open|
|158|Coverage and adversarial benchmarks|open|
|159 (PR)|Unused-substitution provenance|closed; merge ancestry not checked independently|
|160 (PR)|Sequence prefixes|open|
|161 (PR)|Reversed periodic equations|closed; merge ancestry not checked independently|
|162 (PR)|Rational vector inner products|open|
|163 (PR)|Shifted standard limits|merged baseline|

Issue links: https://github.com/RezSat/mathematishia/issues/6, /issues/41, /issues/145, /issues/147 through /issues/158 (same repository). PR links `/pull/159` through `/pull/163`. Search for >163, inspect branches and complete commit/PR chronology next. The latest 12 commit IDs were returned, but message fields were not extracted from that list.

## Audit next steps
Obtain recursive tree (GitHub connector lacks a directly exposed tree-list read; use authorized GitHub REST environment if available), complete all crate files, nested tests, Cargo.lock, LICENSE, design docs, release workflows, tags and release history. Inspect exact-head CI jobs. Retrieve issue comment histories for 41, 147–158 and PR files. Run locked test suite on isolated host with Rust, independently review verifier bodies, then upgrade classifications. Treat source/doc mismatch as a finding rather than fixing implementation during research.

## Live delta register — repository moved during research
A second `fetch_commit(main)` returned `14da67afbb477fdaf7bb944ae9d649d7164557d5`, merge #169, created 2026-12-05 08:51:39 UTC. The pinned source snapshot above remains 9869296. Do not interpret the snapshot table as a final live capability matrix. PR-specific metadata supersedes initial generic issue endpoint status where they disagree; notably #160 and #162 were initially open and subsequently merged. PR descriptions below are scope reports, not independently reviewed bodies. The earlier baseline's CI run 47500307278 was further queried: all 7 jobs individually completed successfully (source distribution 145612606210; Ubuntu checks 145612606386; Windows checks 145612606549; Windows wheel 145612606561; Ubuntu 3.12 wheel 145612606598; macOS wheel 145612606633; Ubuntu 3.10 wheel 145612606680). Logs still not read. LICENSE beginning confirmed Apache 2.0. Latest observed main's CI not yet verified. 

| PR | Later metadata | Increment, per PR description | Merge SHA if merged |
|---|---|---|---|
|159|merged|unused-substitution provenance|0758a4d6988c491bce9c5566f7a02981742534a6|
|160|merged|bounded exact sequence prefixes; public adapters separate|b0545b8b093f5547bded1b5df37e1f82424985a3|
|161|merged|reversed natural-v3 periodic orientation|5f1b873c921ac662755234d9768eb690e7b09bbc|
|162|merged|rational vector inner products; public adapters separate|8393c9a0c5a3749b415e18c8096e2f0bc8a49d79|
|163|merged|shifted standard limits|986929633a0b3b98293f43a1802ab6079edac099|
|164|merged|rootless higher-degree factors via zero Sturm count; still not general endpoints|a827e889d5dec6cc616c27bb3f11bc24102b91d3|
|165|merged|grouped quartic factors (x²+a)(x²+bx+c), b≠0|3616e284e5ff95a18a491e976481bef33ddd93c1|
|166|open|additional exact tangent families, not general inverse targets|—|
|167|merged|19 public and 10 adversarial valid cases, 2 malformed; reported p50/p95|17b82d722f3fef3824b1ca81e9b3f568bb348a5e|
|168|open|bounded primitive endpoint rational-root search|—|
|169|merged|two distinct rational poles of quadratic denominator; repeated/irrational poles out of scope|14da67afbb477fdaf7bb944ae9d649d7164557d5|
|170|open|quadratic completing-square teaching records|—|
|171|open|checked result compatibility contract|—|
|172|open|docs for integrated increments|—|
|173|open|trusted substitution guards|—|
|174|open|more independent v2 fixture coverage|—|
|175|open|explicit natural-v3 calculus notation|—|
|176|open|verified rational-calculus display projections|—|
|177|open|public sequence/inverse parameter adapters|—|
|178|open|factored inequality acceptance tests|—|

PR URLs https://github.com/RezSat/mathematishia/pull/<number>. F-012 and polynomial solver bounds must be revised on a fresh audit even at pinned SHA where #164/#165 are in the returned recent commit list; their body paths were not inspected. F-023 must be split into internal bounded sequence and inner-product capability after verified ancestry, instead of a single missing category. The present research does not change issues/PRs or claim to supersede the coordinator. Full latest-main tree, ancestry and exact-head CI remain the first continuation actions.
