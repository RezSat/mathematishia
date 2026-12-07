# MAT-CAL-0310 — Rothstein–Trager logarithmic part and Risch scope decision

v1 | research_required | calculus | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0309, MAT-ALG-0205. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For square-free residual A/B with deg A<deg B, compute Res_x(B,A−zB') whose roots are residues A(α)/B'(α). For each residue field select gcd(B,A−zB') in Q(z)[x] with algebraic representation; derivative of Σ z log gcd equals residual over C locally. Decide real conjugate pairing, log branches, exact embeddings and certificate. Separate Risch differential field tower (constant field, algebraic dependencies, exponential/log extensions, differential equation subproblem) from heuristic integration; explicitly prohibit claiming nonelementarity without decision procedure. Deliver theorem/source review, proof and staged bounded cases.

## Independently derived public acceptance keys
A/B=1/(x²+1) residues ±1/(2i), real primitive atan x; 1/x residue1, ln|x| real; (2x)/(x²+1) residues1, ln(x²+1). Reject missing complex pairing or branch guard; verify derivative.

## Source and ownership
Reuse existing Integer/Rational, DomainExpression and EvaluationContext; inspect the pinned source tree and existing API/tests before implementation. No dedicated implementation claimed from file names alone.
- development/architecture/MAT-CAL-0310.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-057: [logarithmic part by Rothstein–Trager (RT), LRT alternative](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
