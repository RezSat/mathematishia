# MAT-ALG-0604 — Exact LLL reduction and unimodular basis certificate

v1 | specification_drafted | algebra | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0501, MAT-LIN-0401. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Standalone exact lattice reduction foundation, not polynomial factorization completeness. Input full row-rank integer basis b_0..b_(m-1) in Z^n,m<=n<=12, δ=3/4. Maintain integer unimodular U initialized I, B=U B0. Recompute exact rational Gram-Schmidt b_i*=b_i−Σμ_ij b_j*, μ_ij=<b_i,b_j*>/||b_j*||²; reject zero norm. k=1; size reduce j=k−1..0: q=nearest integer μ_kj (ties to lower integer fixed), b_k-=q b_j and U_k likewise; recompute GS after each. If ||b_k*||² >= (δ−μ_k,k−1²)||b_(k−1)*||², k++; otherwise swap adjacent rows in B,U, k=max(1,k−1). Termination proof: product of squared prefix Gram determinants is positive integer; each swap multiplies potential by factor <δ, size reductions leave it invariant; between swaps finite increments. Coefficient growth controlled by caps; max 4096 row operations and scalar bit budget. Verify U integer, det(U)=±1, B=U B0, full rank, all |μ|<=1/2 and every Lovasz inequality. Output basis and U or resource partial with no reduced claim. This is deterministic exact LLL, no approximation-based rounding.

## Acceptance fixtures and failure tests

B=[[1,1],[1,0]] reduces to signed/permuted unit vectors; verify determinant abs1 and GS norms1. B=[[4,1],[1,0]] same lattice Z². B=[[2,0],[0,3]] is already reduced. Dependent rows [[1,2],[2,4]] invalid. Reject U with det2, changed lattice, forged μ or failing Lovasz. Test lattice basis sign/permutation invariance of lattice, not unique reduced basis.

## Source and ownership

ExactMatrix rank/determinant, MAT-LIN-0501 exact orthogonalization. LLL-to-factoring theorem remains separate research.
- crates/kernel/src/lll.rs (proposed path)
- crates/kernel/tests/lll_mat_alg_0604.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
