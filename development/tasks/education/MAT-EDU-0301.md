# MAT-EDU-0301 — Typed student-step validation and checked hints

v1 | specification_drafted | education | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0302, MAT-SOL-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Given original equation/expression and student step, verify relation under source guards: equivalence vs one-way implication separately. For admitted rational/linear/quadratic slice compare certified sets, diagnostic witness lost/extra root, sign reversal, domain loss or arithmetic error only if proven; otherwise unknown. Hint first applicable checked rule with bound operands, not final answer. Stable rule explanation templates; cap64 steps/nodes4096; no prose proof.

## Independently derived public keys
x(x−1)=0→x−1=0 loses0; sqrt x=−1→x=1 false root; x/x→1 guard loss; 2x+3=7→2x=4 valid. Reject forged diagnosis.

## Source and proposed ownership
step_records.rs, proof_graph.rs, verification.rs, derivation_render.rs.
- crates/kernel/src/student_steps.rs (proposed path)
- crates/kernel/tests/student_steps_mat_edu_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
