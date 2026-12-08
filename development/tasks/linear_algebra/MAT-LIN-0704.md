# MAT-LIN-0704 — Verified rational Jordan chains and matrix exponential

v1 | specification_drafted | linear_algebra | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0302, MAT-LIN-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Initial slice rational eigenvalues with complete rational characteristic factorization, n<=6. For each λ and N=A−λI, compute kernels K_j=ker N^j through j up to algebraic multiplicity, K_0=0. Choose chain-top vectors from K_j modulo K_(j−1)+N K_(j+1) (start largest j; at j=max set K_(j+1)=K_j). Extend exact basis of this subspace to K_j using rank tests, each new v contributes chain N^(j−1)v,...,Nv,v. Number length-j chains =2 dimK_j−dimK_(j−1)−dimK_(j+1). Verify nonzero eigenvector, chain recurrence, total n independent vectors P, AP=PJ (upper unit superdiagonal). If any failure return invariant/refusal, not guessed Jordan form. Then exp(tJ_λ)=e^(λt) Σ_{k=0}^{j−1} t^k N_j^k/k!, exp(tA)=P exp(tJ)P^-1 as exact symbolic entries; verify derivative A E and E(0)=I. No numerical Jordan, complex/algebraic eigenvalue extension later. Cap n6, powers≤6, exact bit budget.

## Derived acceptance keys and adversarial tests
A=[[2,1],[0,2]] P=I, exp=e^(2t)[[1,t],[0,1]]. Nilpotent size3 J gives I+tJ+t²J²/2. diag(1,1) two chains length1. Reject incomplete eigenspectrum, dependent chain top, wrong orientation. For one 2-block+one 1-block dims K1=2,K2=3, one length2 and one length1.

## Source and ownership
ExactMatrix::solve/rank/multiply and rational eigen task; proposed matrix function types.
- crates/kernel/src/jordan_chains.rs (proposed path)
- crates/kernel/tests/jordan_chains_mat_lin_0704.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
