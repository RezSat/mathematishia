# MAT-DIS-0102 — Certified bounded integral max flow and min cut

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem discrete; implementation slice; priority 63; complexity large; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-DIS-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Directed finite graph 2..32 vertices ≤128 edges, nonnegative integer capacities, distinct source/sink, no parallel edges initially. Return integral max flow plus cut witness. No min-cost flow.

## Mathematical and implementation specification
Edmonds–Karp BFS augmenting path in residual graph, bottleneck min residual, update paired reverse residuals; bounded augmentations/work, partial on exhaustion. At no augmenting path, reachable set S in residual graph gives min cut. Independently verify 0≤f≤capacity, conservation at nonterminals, source value, cut includes s not t, sum crossing capacities equals flow; equality proves optimality by weak duality.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/graph_algorithms.rs (planned by prerequisite)`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/graph_algorithms.rs`
- `crates/kernel/tests/max_flow_certificate.rs`

## Independent verification
**Positive / boundary:** s→a cap3,a→t cap2,s→t cap1 => max3, cut {s,a} capacity3; disconnected sink max0.

**Negative / degeneracy / adversarial:** negative capacities, s=t, forged conservation/cut, reverse residual error, cap/bit budget. On exhaustion do not label feasible flow maximal.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-034: [original dossier](../../research/15_ADVANCED_MATHEMATICS.md) — discrete graph algorithms and verification
- ALG-077: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — integer equations, finite groups and graph algorithms
