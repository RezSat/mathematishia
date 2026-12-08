# MAT-SOL-0802 — Square-free coprime projection basis over Q(x) and exceptional fibers

v1 | specification_drafted | equations | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0801, MAT-SEM-0302. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-003.

## Mathematical contract and implementation algorithm
Goal admit repeated/shared factors without relying on generic CAD projection theorem. Treat each nonzero P_i as polynomial in y over rational-function field Q(x). Implement coefficient field using checked reduced rational functions, Euclidean gcd, square-free ladder. Obtain monic square-free blocks with multiplicity; refine pairwise blocks by gcd: if h=gcd(A,B) nonconstant, replace A,B by h,A/h,B/h (drop units), update all original block multiplicity maps, dedup equal blocks. Termination by splitting finite total irreducible-degree partition (track degree measure / number distinct factor groups, cap). For each final monic block clear denominators to Q[x,y] primitive in x, record scaling factor in Q(x). Verify original identity P_i=s_i(x) ∏ B_j(x,y)^{e_ij} exactly by cross multiplication. Project numerator/denominator of every s_i and denominator of every intermediate coefficient relied on for identity, plus leading coefficients/resultants of B_j as MAT-SOL-0801; open cells all scales nonzero, original atom signs from scale sign and block signs with parity multiplicity. At every projection root specialize ORIGINAL P_i, not rational-function factors; evaluate in selected field to handle degree drop/nullification even if intermediate denominators vanish. Zero polynomial originals recorded. Cap y-degree≤4, x coefficient degree≤16 intermediate, blocks≤16, all polynomial ops budget. No factoring over Q(x) beyond square-free/gcd needed, no arbitrary multivariate quantifier elimination.

## Derived acceptance keys, adversarial and boundary cases
P=(y−x)^2(y+1), Q=(y−x)(y−2) shared y−x block with exponents2,1. x(y−1) scale x, at x0 identically zero. P=x y²−x factor scale x times y²−1, x0 all y. P=y²−x² and Q=y−x shared factor; verify sign multiplication. Reject using factors at scale pole, ignoring multiplicities, unverified coefficient field gcd.

## Source and exclusive proposed ownership
RationalFunction exact context and MAT-ALG-0802 field-polynomial algorithms generalized to Q(x). Proposed path.
- crates/kernel/src/cad_projection_basis.rs (proposed path)
- crates/kernel/tests/cad_projection_basis_mat_sol_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
