# MAT-ADV-0401 — Finite propositional logic satisfiability certificates

v1 | specification_drafted | advanced | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Typed Boolean AST finite vars, not mathematical undefined predicates; evaluate truth table for ≤16 vars or deterministic DPLL on CNF with unit propagation. First slice exhaustive truth table compact bitset and satisfying assignment, unsat iff all assignments false; verify complete enumeration order and AST evaluation, tautology via negation unsat, implication by A∧¬B. Distinguish unknown/budget. No first-order quantifier/SMT claim. Cap AST256,nvars16,work budget; optional later resolution certificates.

## Independently derived public keys and adversarial cases
p∨¬p tautology; p∧¬p unsat; (p→q)∧p implies q; p∨q doesn't imply p witness p=false,q=true. Reject partial assignment as unsat proof.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/propositional_logic.rs (proposed path)
- crates/kernel/tests/propositional_logic_mat_adv_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
