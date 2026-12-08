# MAT-SOL-0803 — Complete complex exponential-polynomial equation families

v1 | specification_drafted | equations | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0401, MAT-NUM-0602, MAT-ADV-0301. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-004.

## Mathematical contract and implementation algorithm
Admit equation Σ_{j=0}^d c_j exp(j a z)=0 with c_j∈Q(i), nonzero a∈Q(i), d≤8; optional rational exponential expression numerator/denominator in w. Substitute w=exp(a z), range C\{0}; solve polynomial numerator completely over C with certified selected complex roots. Exclude w=0, verify denominator/guard polynomials nonzero at each selected root using exact algebraic complex gcd/root identity (for nonrational roots, use selected complex rectangle gcd overlap/refinement; if not yet supported return partial). Each admitted w gives z=(Log w+2π i k)/a,k∈Z, principal Log representative with explicit branch policy, not numerical complex equality; proof exp periodic and surjective onto nonzero C. If numerator identically zero, result all z with excluded periodic families, not finite list. a=0 evaluate constant original expression and domain; no division by zero. Complex sin/cos equations via w=e^(iz), sin=(w−w^-1)/(2i),cos=(w+w^-1)/2, rational expression and w≠0; include denominator restrictions. Cap d8, families≤16, exact algebraic log symbolic representation requires reviewed typed expression; numerical display optional enclosure. No complex order, no arbitrary mixed z and exp z equation.

## Derived acceptance keys, adversarial and boundary cases
exp z=−1 ->z=iπ+2πik; exp(2z)=4 ->z=ln2+πik; exp z=0 empty; sin z=0 ->kπ, cos z=2 -> w=2±sqrt3, z=−i Log w+2πk. exp z denominator canceled but excluded w=1 retained. Reject principal solution only, w0 admitted, unresolved root marked complete.

## Source and exclusive proposed ownership
Complex polynomial isolation, branch-enclosure tasks; general exact symbolic complex log representation reviewed separately.
- crates/kernel/src/complex_exp_equations.rs (proposed path)
- crates/kernel/tests/complex_exp_equations_mat_sol_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Dependency reconciliation (v2)
Additional mandatory verified prerequisites: MAT-ALG-0905, MAT-ALG-0906. The later concrete algorithm supplies the missing operation; the earlier task does not by itself establish this capability. No readiness promotion.
