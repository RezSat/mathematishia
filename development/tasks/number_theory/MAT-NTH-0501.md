# MAT-NTH-0501 — Bounded Pollard rho divisor discovery without primality overclaim

v1 | specification_drafted | number_theory | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0301, MAT-NTH-0202. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For positive composite candidate n odd after small trial division, deterministic seeded polynomial map f(x)=x²+c mod n, Floyd x=f(x),y=f(f(y)), d=gcd(|x−y|,n). If 1<d<n exact divisor; if d=n restart with next bounded seed/c; d=1 continue. No promise termination or primality from failure; recursively factor split, only mark prime via existing trial/Pratt proofs. Return exact product of certified prime factors and unresolved composite/unknown cofactor. n≤128bits, seeds≤16, iterations≤4096 each within cumulative budget; deterministic reproducibility, no cryptographic claim.

## Coordinator-derived public acceptance keys
n=91 can exhibit proper divisor7 or13; n=8051 product83*97; n prime101 must not falsely return composite; n=1 unit; d=n restart, not split. Reject forged divisor or unresolved marked prime.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/integer_factor_search.rs (proposed path)
- crates/kernel/tests/integer_factor_search_mat_nth_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
