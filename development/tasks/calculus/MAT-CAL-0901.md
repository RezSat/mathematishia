# MAT-CAL-0901 — Decision procedure for elementary integrals r(x) exp(p(x))

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0601, MAT-CAL-0403. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-030.

## Mathematical contract and implementation algorithm
Scope r∈Q(x), nonconstant p∈Q[x], no parameter variables, char0. Mathematical theorem (Conrad, Impossibility theorems for elementary integration, Theorem 4.4, see https://math.stanford.edu/~conrad/papers/elemint.pdf; independently review theorem and hypotheses): r exp(p) admits elementary primitive over complex elementary functions iff there exists g∈C(x) with g'+p'g=r. This is a special case, not general Risch. Proof sketch: t=exp(p) transcendental over C(x) (growth in suitable complex direction), differential field C(x,t), t'=p't, analytic constants C. Liouville representation primitive derivative as Dv+Σ c D u/u with rational v,u after theorem; compare polynomial part in t at infinity. Log derivatives have t-degree≤0; coefficient of t in Dv is g'+p'g, hence rational solution required. Sufficiency direct derivative. Pole/degree bounds from MAT-CAL-0601 remain valid over C: denominator divides rational H=gcd(D,D'), because pole order k+1 and no other poles. A complex coefficient solution of the resulting finite Q-linear system implies rational solution by exact row reduction; thus Q solver complete for C ansatz. If r=0 trivial; constant p dispatch ordinary rational integral; constant nonzero r theorem extension must be explicitly reviewed (proof coefficient argument applies). Output Elementary(primitive g exp p) with derivative proof, or ProvenNonElementary {theorem_id, normalized r,p, pole_or_degree_or_inconsistent_linear_certificate}, only after independent theorem approval. Resource/unsupported separate, no proof from bounded search failure. Source intervals where r defined; no global complex branch claim. Degree≤12, matrix cap per prior task, theorem ID stable. Can optionally return named special function via separate exact derivative registry, still distinguish elementary status.

## Derived acceptance keys and adversarial tests
∫e^(−x²) dx: a=p'=−2x, r1, d0,e1,H1 ->degG=−1, no rational solution; non-elementarity only theorem gate. ∫e^x/x simple pole impossible. ∫2x e^(x²) dx=e^(x²). ∫(x³+2x)e^(x²/2) dx=x² e^(x²/2). Reject p constant use of theorem, resource as non-elementary, unreduced pole.

## Source and proposed exclusive ownership
MAT-CAL-0601 gives exact finite linear ansatz. Reference theorem located by external search; primary full proof and independent reviewer still required.
- crates/kernel/src/exponential_liouville.rs (proposed path)
- crates/kernel/tests/exponential_liouville_mat_cal_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
