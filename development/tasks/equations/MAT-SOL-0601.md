# MAT-SOL-0601 — Complete cylindrical sign decomposition for affine-in-y rational atoms

v1 | specification_drafted | equations | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0306, MAT-SOL-0201, MAT-ALG-0203. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Initial exact CAD slice: Boolean atoms sign of P_i(x,y)=a_i(x)y+b_i(x), Q[x] coefficients degree<=4, <=6 atoms. All variables real, x projection variable. Build projection polynomials: every nonzero a_i,b_i and every nonzero cross determinant a_i b_j−a_j b_i. Constants no roots; identically zero ignored but recorded. Isolate complete sorted distinct real roots; partition R into point sections and open intervals incl unbounded. For open x cell choose exact rational sample x0 via root bounds. For each i, if a_i identically0, sign b_i constant in cell (or zero). Else a_i nonzero throughout cell; graph y_i=−b_i/a_i continuous, relative order constant by cross determinant signs. Deduplicate identical functions only when determinant identically zero; order at sample. Lift into y sections and open sectors, record sign of each atom by coefficient sign and relative position; no sample-only inference. For x point α evaluate a_i,b_i exactly; if a_i(α)=0 use constant b_i sign; else algebraic y_i via division and compare; sort/deduplicate, same sign method. Evaluate Boolean tree on cells. Exists y: OR cell truth across stack; Forall y: AND. Project to exact x interval union; optionally return full cylindrical cells with rational-function boundary on open intervals and algebraic endpoints on sections. Verify all projection polynomials, root sets, sample locations, exact graph ordering and every y sector/section including unbounded. Proof sign invariant: coefficients nonzero and pairwise graph differences cannot change sign on connected x cell. Caps projected degree8, root count64, total cells<=1024; refuse on incomplete root set. No quadratic-in-y or general CAD theorem required for this slice.

## Acceptance fixtures and failure tests

∃y [y>x ∧ y<0] -> x<0; ∀y [(x y≥0)∨(x y≤0)] all x; ∃y [xy=1] -> x≠0; ∃y [xy=0 ∧ y=1] -> {0}; ∃y [y=x ∧ y=−x] ->{0}. Coincident graphs y=x and 2y=2x one section. Nullification x=0 for xy requires all-y zero sign, not omitted. Reject missed crossing, sector, unbounded domain or point stratum.

## Source and ownership

MultivariatePolynomial::terms/degree_in and exact root isolation; MAT-SOL-0306 is broader research gate, this proof restricted affine.
- crates/kernel/src/cad_affine_y.rs (proposed path)
- crates/kernel/tests/cad_affine_y_mat_sol_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
