# MAT-CAL-0902 — Differential field polynomial and rational tower derivation kernel

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0802, MAT-CAL-0801. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-031.

## Mathematical contract and implementation algorithm
Define first transcendental tower K=Q(x)(t) with explicit derivation D(x)=1, D(t)=a(x) t for exponential generator, or D(t)=a(x) for logarithmic generator (a rational; actual log generator requires a=u'/u with u positive real or local complex branch, verified). Elements rational in t over Q(x), normalized numerator/denominator, denominator nonzero, context includes generator definition and guards. D(Σ c_i t^i)=Σ c_i' t^i+Σ i c_i t^(i−1)D(t); rational quotient rule. Verify product/quotient derivative identities exactly in formal tower. No algebraic independence assumed for arbitrary supplied generator: admit exp(nonconstant rational polynomial) or log(x) only with theorem review of transcendence over Q(x); other definitions formal indeterminate, no semantic embedding claim. For exp tower D preserves t-polynomial degree; log lowers generator term degree; verify structural invariants and coefficient field operations. Provide degree and pole data to later Risch reduction. Cap t degree8,x coefficient degree16, terms128, bit/work. No constant-field decision/general tower integrability here.

## Derived acceptance keys and adversarial tests
t=e^x, D(x t)=t+x t; D(1/t)=−1/t. t=ln x, D(t²)=2t/x on x>0. Formal t with D(t)=0 constant indeterminate not semantic log; reject unsupported generator relation. Verify D(fg)=fDg+gDf.

## Source and proposed exclusive ownership
Existing RationalFunction and field-polynomial tasks; formal differential field foundation for scoped Risch.
- crates/kernel/src/differential_tower.rs (proposed path)
- crates/kernel/tests/differential_tower_mat_cal_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
