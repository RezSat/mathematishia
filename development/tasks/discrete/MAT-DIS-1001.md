# MAT-DIS-1001 — Exact bounded graph coloring with optimality certificates

v1 | specification_drafted | discrete | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0301. Owner manages implementation. Extended scope X-063.

## Mathematical contract and implementation algorithm
Simple undirected graph, self-loop no proper coloring witness, dedup edges. Greedy DSATUR gives verified upper bound, clique gives lower bound (not maximum unless proven). For k from lower to upper−1 exhaustive DFS assign colors; deterministic next vertex, restrict new color to at most one beyond maximum used by renaming symmetry. Record every permitted branch or conflict edge. Exhausted tree proves non-k-colorable; first successful plus lower proof yields chromatic number. Cap vertices24,nodes100000, certificate and work; resource returns bounds and coloring, not exact. Verify search tree independently.

## Derived acceptance keys and adversarial tests
K3=3,path3=2,C5=3; zero vertices convention0, nonempty edgeless1. Reject omitted branch, self-loop accepted, heuristic lower called proof.

## Proposed public route
graph.chromatic_number (structured): vertex_count:N,edges:[[N,N]] -> coloring,lower_bound,upper_bound,optimality_certificate optional. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/graph_coloring.rs (proposed)
- crates/kernel/tests/graph_coloring_dis_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
