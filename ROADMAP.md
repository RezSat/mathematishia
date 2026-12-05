# Roadmap

This file tracks implemented areas and the next domain extensions. See [CAPABILITIES.md](CAPABILITIES.md) for source locations and [the CAS architecture](docs/design/cas-platform.md) for mathematical invariants.

## Implemented

- Exact arbitrary-precision integers and rationals; immutable symbolic expressions with structural canonicalization.
- Unevaluated sine, cosine, tangent, exponential and logarithm nodes; nested real/complex domain-aware parsing and condition propagation.
- Verified analytic chain rules for sine, cosine, exponential, tangent and real logarithm, with explicit prerequisites.
- Five checked exact analytic constant identities with inherited domain restrictions and fixed rule provenance.
- Bounded expression/equation parser and Rust CLI, with exact decimal literals and selected implicit multiplication.
- Univariate rational-polynomial arithmetic, long division, GCD, differentiation and verified square-free decomposition.
- Canonical bounded sparse multivariate polynomial arithmetic, partial differentiation, substitution and evaluation.
- Exact bounded conversion between `Expr` / `DomainExpression` and multivariate Q-polynomials in an explicit ambient ring, retaining historical domain conditions.
- Independently verified bounded expansion of supported multivariate sums, products and positive integer powers.
- Ordered exact multivariate division with independently verified quotient/remainder; no Gröbner normal-form claim.
- Bounded proof-checked final-result explanations for ordered multivariate division, without fabricated intermediate traces.
- Exact polynomial antiderivatives and definite integrals at rational endpoints, with independent verification.
- Verified exact rational-multiple primitives for sine, cosine and exponential of nonconstant rational-affine arguments.
- Checked integration dispatch for bounded polynomial and supported affine analytic sums, with exact polynomial definite integrals at rational bounds.
- Verified finite-point rational-function limits and exact real inequalities with degree-at-most-two factors and source exclusions, exposed through CLI and Python.
- Extended Euclidean algorithm with verified polynomial Bézout certificates and modular inverses in Q[x].
- Canonical quotient-ring arithmetic in Q[x]/(m), including nonunits and signed powers.
- Exact rational matrices, rank, RREF, determinant, inverse and linear systems including affine solution families.
- Certified embedded quadratic fields with exact arithmetic, conjugation, trace, norm and independently checked minimal polynomials.
- Certified rational factors, including bounded quartic splitting and modular irreducibility proofs for higher degrees.
- Exact small-prime polynomial arithmetic, bounded finite-field factorization, coprime Hensel lifting and verified factor reconstruction. Unresolved cofactors remain explicit.
- Abstract irreducibility-certified extensions of degrees two through eight, with exact field arithmetic and checked minimal polynomials for supported elements.
- Domain-aware rational expression parsing, exact normalization over Q(x), differentiation, point evaluation and rational-root solving through degree two.
- Exact rational-linear, selected quadratic and rational-equation solving with domain exclusions.
- Exact multivariable affine equation systems with verified empty, unique and affine solution sets.
- Certified bounded rational real-root bracketing and independent endpoint verification.
- Exact bounded Sturm counts and complete certified dyadic isolation of distinct real roots for unrestricted nonzero square-free Q[x].
- Source-bound rational equation solution certificates and bounded real/complex semantic precondition reports.
- Exact partial complex polynomial zero sets, retaining unresolved higher-degree cofactors.
- Exact representation and verification of quadratic real irrational and complex roots.
- Formal symbolic derivatives for sums, products and positive integer powers.
- Typed scalar conditions, guarded reciprocal cancellation and composite definedness obligations.
- Proof graph for expression-equality steps, multiple condition dependencies and independent rule checks.
- Checked structured derivation rendering for supported proof graphs, linear equations and symbolic derivatives.
- Public typed problem results distinguishing solved, conditional, partial, unsupported, undefined and resource refusal outcomes.
- CLI automatic equation dispatch, checked root sets, full bounded polynomial expansion, supported integral sums and exact constant evaluation; Python typed roots, Sturm counts, expansion, integral sums and analytic identities.
- Shared versioned result adapter in the CLI and Python, with matched affine-system, ordered multivariate division, Sturm and root-refinement interfaces.
- Permanent compiled CLI benchmark (170 cases), independent metamorphic and forged-certificate tests.
- Experimental Python bindings, platform wheel tests and source-distribution rebuild.

## In progress / next

1. Extend the checked bounded Buchberger implementation to wider ideals and resource limits; expand exact algebra simplification without assuming arbitrary generators give unique normal forms.
2. Extend analytic domain contracts to safe symbolic rewriting, additional derivatives and explicit complex branch handling.
3. Extend nonlinear equations, higher-degree inequalities and non-affine systems. Extend certified root isolation to repeated factors and source-restricted equations.
4. Extend the implemented checked division traces and structural JSON with step evidence for additional equation, algebra and calculus methods.
5. Extend limits beyond finite-point rational functions, and broaden elementary integration and series with explicit supported domains and unresolved results.
6. Expand rational factorization beyond the bounded reconstruction path; improve algebraic embeddings and general arithmetic.
7. Add exact linear-algebra extensions, targeted symbolic matrix operations and certified algebraic root representations beyond quadratic factors.
8. Extend schema v1 to additional mathematical operations, extend the real-question benchmark with each frontend feature, and stabilize package releases.

The implemented proof graph checks dependencies and supported rule evidence; it is not a general theorem prover.

Bounded Gröbner certificates, affine absolute-value equations, exact special angles, domain-selected polynomial roots, rational calculus checks and structural step records are implemented. Remaining work includes general periodic solution families, more general piecewise expressions, full domain-provenance adoption and more structured result types.


## A/L release priority

Keep Mathematishia a general-purpose, fully native Rust CAS. Prioritize broader school and advanced-level mathematics: radicals, powers and logarithms; general periodic trigonometric equations; nonlinear and piecewise equations; integration methods; analytic and infinite limits; series, vectors, complex numbers, and coordinate geometry. Introduce bounded strategy selection and genuinely distinct checked alternative methods where useful. Every new operation should preserve source domains, expose precise partial/unsupported outcomes, and include checked evidence and executable frontend regressions. External CAS software is permitted only for independent test references, never runtime solving. Coverage and performance measurements must distinguish complete solutions, partial results, refusals, and invalid inputs.

## Wave 2 delivered and next priorities

Bounded school strategies are now available through the additive `school` interface, with exact checked evidence for radicals, rational derivatives, polynomial-trigonometric integration and substitution, factorable inequalities, selected analytic and infinite limits, affine periodic equations, piecewise-affine equations, polynomial strategy selection and a distinct quadratic alternative. Legacy entrypoints remain unchanged; see the capability index for exact limits. The public and held-out benchmarks are established, with 292 and 126 cases respectively. Broader proof traces and 1,000 representative valid public cases remain targets, not claims of current coverage.

Next: complete outstanding source-provenance adoption, broaden the bounded natural-v3 grammar and real-power calculus; extend the checked logarithmic primitives to wider integration; expand sequences, series, vector/coordinate geometry, statistics and mechanics beyond formula-only arithmetic; extend independent benchmarks and actual teaching-step coverage. Keep refusal and partial outcomes explicit.

The unified v2 student solution interface now exposes verified native
strategy traces for supported polynomial strategies, rational derivatives
and sign charts. Extend teaching coverage to other calculus, equation
and algebraic strategies; add independently checked alternatives rather
than inferred explanatory steps. Keep the original-source restrictions
and explicit coverage/refusal contracts when adding broader mathematics.

The next verified increments preserve source provenance for unused-symbol
substitution, admit reversed periodic equalities in natural-v3, check grouped
quartics, and admit higher-degree sign-chart factors with a verified zero real
root count. The [compiled v2 corpus](tests/problem_corpus/SOLUTION_V2.md)
adds independently keyed regressions for the unified public route. Broader
provenance, endpoint representation, and benchmark coverage remain open.
