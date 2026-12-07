# MAT-OPT-0301 — Bounded exact LP vertex optimization

v1 | specification_drafted | optimization | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0101, MAT-LIN-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Compact Ax≤b with explicit finite box bounds, n≤4,m≤24. Enumerate all n-active-row subsets, solve nonsingular exact systems, check constraints and deduplicate vertices. Bounded nonempty polytope has vertex, linear optimum at vertex including lower-dimensional cases; verify exhaustive combination list or primal-dual certificate. Return best value/optimal vertices, not entire face unless specified; no vertices after exhaustive search => infeasible. Cap10626 combinations and shared budget; no unbounded simplex claim.

## Independently derived public keys
max x+y on [0,1]² ->2 at(1,1); x+y≤1 ties (1,0),(0,1); contradictory bounds infeasible; reject omitted subset.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/linear_program.rs (proposed path)
- crates/kernel/tests/linear_program_mat_opt_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-036: [linear programming contract](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
