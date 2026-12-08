# MAT-EDU-1203 — Reproducible curriculum practice templates with exact answer and misconception checks

v1 | specification_drafted | education | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-EDU-0303, MAT-EDU-1201, MAT-EDU-1202. Owner assigns execution. Extended scope X-130.

## Mathematical contract and implementation algorithm
Extend seeded generator with bounded templates: quadratic from chosen rational roots (including repeated), linear system from chosen solution and invertible matrix, polynomial derivative/integral from known primitive, probability from finite exact PMF, inequality from factor sign chart. Each template preconstructs expected answer independently from solver, then checks actual solver result and source domain; if unsupported/contradiction skip with explicit generator refusal, cap attempts. Difficulty metadata structural (degree, coefficient size, branches, verified steps), not invented pedagogical score. Generate distractors by specific invalid rule (sign reversal, omitted constant, denominator addition) and independently verify not equivalent; if distractor accidentally correct reject it. Return question records, separately keyed answers, reproducible seed/version and template ID; no answer leakage in student payload, no LLM content. Count≤64, attempts≤256, cumulative.

## Derived acceptance keys and adversarial cases
chosen roots2,3 ->x²−5x+6, both expected; x² primitive x³/3+C, distractor x³ wrong; linear system singular draw rejected for unique template. Same seed/version exact replay.

## Public operation
education.curriculum_practice (structured): template:S,seed:Z,count:N,difficulty_constraints:TypedObject -> questions,separate_answer_key,verified_generation_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/curriculum_templates.rs (proposed)
- crates/kernel/tests/curriculum_templates_edu_1203.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
