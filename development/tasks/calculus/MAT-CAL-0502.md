# MAT-CAL-0502 — Bounded L'Hôpital applicability and indeterminate form verification

v1 | research_required | calculus | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0302, MAT-CAL-0303. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Admit one-sided finite or infinite limit of quotient f/g with checked differentiability on punctured interval, g'≠0 everywhere there, verified original 0/0 or ±∞/±∞ and derivative quotient limit via existing simpler algorithms. Apply reviewed one-sided L'Hôpital theorem only if all hypotheses hold; no implication converse, no automatic repeated differentiation without renewed hypotheses. Bound 4 applications, expression cap; preserve source domain, if derivative limit unknown fallback unknown. Use exact polynomial/rational/analytic jets for certificates, not numerical guesses. Research gate: primary theorem including infinite cases and endpoint convention; derive explicit verifier rule.

## Coordinator-derived public acceptance keys
sin x/x at0 ->1; (exp x−1)/x ->1; x/(1+x) at∞ ->1; x/x² at0 diverges one-sided as appropriate. f/g not 0/0 or ∞/∞ cannot apply merely derivative ratio; reject g' zero on required interval.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- development/architecture/MAT-CAL-0502.md (proposed path)
Deliver reviewed mathematical proof and counterexamples, precise representations/signatures and resource/termination semantics, concrete follow-on implementation slices and independent review. Do not implement unresolved theory or assert completeness.

## Acceptance and public integration
Specify future Rust/CLI/Python semantics and release compatibility; independently review theorem and exact fixtures before implementation.

## Research
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
