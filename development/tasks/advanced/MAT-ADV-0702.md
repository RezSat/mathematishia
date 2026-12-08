# MAT-ADV-0702 — Exact generating-function combinatorics and partitions

v1 | specification_drafted | advanced | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0302, MAT-STA-0101. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Integer partition p(n) using DP product ∏_{k=1}^n (1−x^k)^−1 mod x^(n+1): p[0]=1, for k1..n for j=k..n ascending p[j]+=p[j−k]. Ascending permits repeated k, descending counts distinct parts. Prove by induction coefficient counts partitions with parts≤k; exact integers. Also Stirling numbers second kind S(n,k)=S(n−1,k−1)+k S(n−1,k), S(0,0)=1, out-of-range0; Bell B_n=sum. First kind unsigned recurrence c(n,k)=c(n−1,k−1)+(n−1)c(n−1,k), signed explicit factor. Return exact combinatorial count and recurrence certificate (independent verification small enumeration), n≤256 partitions,n≤128 Stirling, O(n²), bit/work caps. No asymptotic counts as exact.

## Derived acceptance keys and adversarial tests
p0=1,p4=5,p5=7; distinct partitions4=2 ({4},{3,1}); S(4,2)=7,B4=15; c(4,1)=6. Reject negative n and descending vs ascending mix-up.

## Source and ownership
Formal series and factorial/binomial tasks.
- crates/kernel/src/partition_counts.rs (proposed path)
- crates/kernel/tests/partition_counts_mat_adv_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
