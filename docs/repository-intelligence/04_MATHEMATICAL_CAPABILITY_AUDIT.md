# Capability audit — bounded first pass

Pinned 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. IDs are permanent audit IDs, not product API IDs. State numbers use requested taxonomy. These classifications are provisional source-backed bounds, not independent validation. Each detailed record is in capability_inventory.json. Negative public exposure requires caller audit. No item assigned state 1 (independent verification by this audit).

## CORE-EXPR — Exact scalar and semantic IR

- Evidence: [crates/mathema/src/expr.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/mathema/src/expr.rs); Expr, ExprView, Integer, Rational. Expr L14; ExprView L33.
- Scope/limit: Structural commutative normalization; zero annihilation; unary functions; arbitrary precision integers and exact rationals. No complete branch semantics.
- Classification: 2, 6; static evidence, historical CI only.
- Public surface: Rust semantic API; frontends lower into it.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CORE-DOMAIN — Construction domain and historical conditions

- Evidence: [crates/mathema/src/definedness.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/mathema/src/definedness.rs); DomainExpression, definedness_obligations_in_domain. DomainExpression L52; definedness_obligations L484; definedness_obligations_in_domain L494.
- Scope/limit: Integer powers and admitted functions. External history not certified; raw Expr cannot reconstruct erased exclusions.
- Classification: 2, 6; static evidence, historical CI only.
- Public surface: Rust + parser paths; adoption audit required.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CORE-ASSUME — Conservative assumptions

- Evidence: [crates/kernel/src/assumptions.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/assumptions.rs); Assumptions, assess. Assumptions L43; assess L81.
- Scope/limit: Exact facts and supplied premises; not theorem proving.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; caller reachability pending.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CORE-BUDGET — Resource admission and metering

- Evidence: [crates/kernel/src/context.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/context.rs); ResourceLimits, EvaluationContext. ResourceLimits L37; EvaluationContext L229.
- Scope/limit: Default 2048 nodes, depth 128, 4096 scalar bits, degree 32, 12 distribution steps, 1e6 work units, 16384 intermediate bits, power 32, 32 conditions; no OS isolation.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Shared across Rust/CLI/Python; per-call coverage varies.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-REWRITE — Guarded cancellation and distribution

- Evidence: [crates/kernel/src/guarded_rewrite.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/guarded_rewrite.rs); cancel_symbol_inverse_once, verify_guarded_rewrite_step. cancel_symbol_inverse_once L99; verify_guarded_rewrite_step L152.
- Scope/limit: Rule-specific cancellation; companion conditional_rewrite/domain_operations and lib.rs distribution; proof graph not universal.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: Rust; legacy/steps paths need tracing.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-POLY-Q — Univariate Q polynomials

- Evidence: [crates/kernel/src/polynomial.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/polynomial.rs); RationalPolynomial. RationalPolynomial L13.
- Scope/limit: Canonical dense coefficients; arithmetic, differentiation, evaluation; separate conversion/division/gcd.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; selected CLI/Python operations.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-POLY-MULTI — Sparse multivariate Q polynomial algebra

- Evidence: [crates/kernel/src/multivariate_polynomial.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/multivariate_polynomial.rs); MultivariatePolynomial, MultivariateLimits. MultivariateLimits L18; MultivariatePolynomial L226.
- Scope/limit: Explicit ordered ring, nonnegative exponent vectors; bounded intermediate; conversion via multivariate_expr.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust + selected advanced routes.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-EXPAND — Checked polynomial expansion

- Evidence: [crates/kernel/src/expand_polynomial.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/expand_polynomial.rs); expand_polynomial, verify_polynomial_expansion. polynomial L30; expand_polynomial L97; verify_polynomial_expansion L131.
- Scope/limit: Sparse bridge and exact check; unsupported/refusal distinct.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::Expand; CLI/Python problem and legacy.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-DIV-MULTI — Ordered multivariate division

- Evidence: [crates/kernel/src/multivariate_division.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/multivariate_division.rs); divide_multivariate, verify_multivariate_division. divide_multivariate L128; verify_multivariate_division L210.
- Scope/limit: Lex monomial order, divisor priority, exact recomposition, remainder not canonical absent Gröbner basis.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: Rust; advanced/steps/divisiontrace.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-BEZOUT — Extended polynomial GCD

- Evidence: [crates/kernel/src/extended_gcd.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/extended_gcd.rs); extended_gcd, verify_extended_gcd, inverse_mod_polynomial. gcd L66; verify_extended_gcd L104; extended_gcd L159; inverse_mod_polynomial L233.
- Scope/limit: Q[x] Euclidean divisions and Bézout identity.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; CLI/Python regression files.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-SQFREE — Square-free decomposition

- Evidence: [crates/kernel/src/square_free.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/square_free.rs); square_free_decomposition, verify_square_free_decomposition. square_free_decomposition L105; verify_square_free_decomposition L174.
- Scope/limit: Monic factors by increasing multiplicity; no irreducibility or roots claim.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; factorization pipeline.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-FACTOR-Q — Rational polynomial factoring

- Evidence: [crates/kernel/src/rational_factorization.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/rational_factorization.rs); factor_rational_polynomial, verify_rational_factorization. polynomial L161; verify_rational_factorization L244; factor_rational_polynomial L369.
- Scope/limit: Certified factors; explicit unresolved cofactor; complete irreducibility through degree 3 per module contract, bounded root enumeration; quartic/modular helpers.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; legacy factor and Python regression.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-FINITE-FIELD — Finite prime field arithmetic

- Evidence: [crates/kernel/src/finite_field.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/finite_field.rs); FiniteFieldPolynomial, is_small_prime, is_irreducible. is_small_prime L33; FiniteFieldPolynomial L70; prime L124; is_irreducible L291.
- Scope/limit: Bounded prime p; canonical coefficients; integer arithmetic.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; modular polynomial tests.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-FACTOR-FP — Finite field factorization

- Evidence: [crates/kernel/src/finite_field_factorization.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/finite_field_factorization.rs); factor_finite_field, verify_finite_field_factorization. verify_finite_field_factorization L133; factor_finite_field L173.
- Scope/limit: Monic divisors enumerated in degree order, partial when capped. Verify exact recomposition and irreducibility of reported factors.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; caller tracing pending.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-HENSEL — Coprime Hensel pair lift

- Evidence: [crates/kernel/src/hensel_lift.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/hensel_lift.rs); hensel_lift_pair, verify_hensel_pair. verify_hensel_pair L286; hensel_lift_pair L336.
- Scope/limit: Z[x], m=p^k, coprime mod p; lift one step m to mp.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; modular factoring dependency.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-MOD-IRRED — Modular irreducibility witness/reconstruction

- Evidence: [crates/kernel/src/modular_irreducibility.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/modular_irreducibility.rs); modular_irreducibility_witness, verify_modular_irreducibility. verify_modular_irreducibility L63; modular_irreducibility_witness L78.
- Scope/limit: Primitive integer degree preserved mod p; Gauss lemma; reconstruction exact division, failure not proof.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; rational factor/field integration.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-RESIDUE — Polynomial quotient ring

- Evidence: [crates/kernel/src/polynomial_residue.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/polynomial_residue.rs); PolynomialResidue, verify_residue_product. PolynomialResidue L40; verify_residue_product L178.
- Scope/limit: Q[x]/(m), not necessarily field; inverse may fail.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; advanced CLI/Python tests.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-ALGEBRAIC — Exact quadratic algebraic roots

- Evidence: [crates/kernel/src/algebraic.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/algebraic.rs); ExactQuadraticRoot, verify_algebraic_roots. ExactQuadraticRoot L37; roots L134; verify_algebraic_roots L282.
- Scope/limit: Monic minimal polynomial + branch for irreducible degree 2; no general algebraic-number embedding.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; polynomial/source solutions.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-QFIELD — Quadratic field arithmetic

- Evidence: [crates/kernel/src/quadratic_field.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/quadratic_field.rs); QuadraticField, QuadraticElement, verify_quadratic_minimal_polynomial. QuadraticField L74; polynomial L127; QuadraticElement L146; minimal_polynomial L291; verify_quadratic_minimal_polynomial L336.
- Scope/limit: Distinguished real/complex embedding; norm/trace/conjugate/inverse.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; CLI/Python advanced tests.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-EXTFIELD — Certified abstract algebraic extensions

- Evidence: [crates/kernel/src/algebraic_extension.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/algebraic_extension.rs); CertifiedAlgebraicField, AlgebraicExtensionElement. CertifiedAlgebraicField L57; AlgebraicExtensionElement L140.
- Scope/limit: Abstract Q[alpha] with irreducible modulus; no selected real/complex embedding. Minimal polynomial via linear dependence and annihilation/irreducibility check.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust; extension tests.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-GROEBNER — Buchberger and ideal membership

- Evidence: [crates/kernel/src/groebner.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/groebner.rs); groebner_basis, verify_groebner_basis, ideal_membership. groebner_basis L577; verify_groebner_basis L587; ideal_membership L649.
- Scope/limit: Lex over Q; checks ideal inclusions and S-pairs; restricted expressions refused; not arbitrary solution sets.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: ProblemOperation::GroebnerBasis/IdealMembership.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ALG-RATIONAL — Rational partial functions

- Evidence: [crates/kernel/src/rational_function.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/rational_function.rs); RationalFunction, restrict_nonzero, algebraically_equivalent. RationalFunction L99; restrict_nonzero L138; algebraically_equivalent L159.
- Scope/limit: Monic normalized denominator/exclusions; removed poles preserved; conversion via rational_expression.
- Classification: 2, 6; static evidence, historical CI only.
- Public surface: Rust + legacy/structured paths.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## EQ-LINEAR — Exact linear equation

- Evidence: [crates/kernel/src/solve_linear.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/solve_linear.rs); solve_linear_equation, LinearSolveResult. LinearSolveResult L101; solve_linear_equation L154.
- Scope/limit: Rule-specific linear proof; legacy normalized equation distinct from strict source binding.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::SolveLinear; school/source-bound route separate.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## EQ-RATIONAL — Rational-linear/quadratic equations

- Evidence: [crates/kernel/src/rational_equation.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/rational_equation.rs); verify_rational_equation, RationalEquationResult. RationalEquationResult L41; verify_rational_equation L138.
- Scope/limit: Q roots, original poles excluded, all admissible not all Q; rational_quadratic companion. No Q roots ≠ no R/C roots.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::SolveRational and source school.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## EQ-POLYNOMIAL — Polynomial equation dispatch and structured patterns

- Evidence: [crates/kernel/src/polynomial_equation_dispatch.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/polynomial_equation_dispatch.rs); solve_polynomial_equation, verify_polynomial_equation, solve_school_polynomial_equation. solve_polynomial_equation L161; verify_polynomial_equation L199; solve_school_polynomial_equation L859.
- Scope/limit: Degree<=2 exact; >2 factor search then supported factors; unresolved cofactors; pattern substitution MAX_SUBSTITUTION_POWER=4.
- Classification: 2, 5, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::PolynomialEquation, solve/solution; narrow alternatives.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## EQ-SOURCE — Source-bound rational solution set certificates

- Evidence: [crates/kernel/src/solution_certificates.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/solution_certificates.rs); certify_solution_set, verify_solution_set. certify_solution_set L378; verify_solution_set L431.
- Scope/limit: Externally supplied source, residual, Q/R/C, exact degree 1/2 factors, omitted small cofactor rejected; higher degree may remain partial.
- Classification: 2, 7, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::SolveSourceEquation.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## EQ-ABS — Absolute and piecewise affine equations

- Evidence: [crates/kernel/src/absolute_equations.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/absolute_equations.rs); solve_absolute_equation, solve_piecewise_equation, verify_piecewise_equation. solve_absolute_equation L382; solve_piecewise_equation L1093; verify_piecewise_equation L1133.
- Scope/limit: Bounded real affine cases; typed total functions or explicit source domain, no general non-affine abs solver.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: school abs_sum/piecewise; typed Rust.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## INEQ-RATIONAL — Exact rational inequalities

- Evidence: [crates/kernel/src/inequalities.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/inequalities.rs); solve_rational_inequality, solve_factored_expression_inequality, verify_inequality_result. verify_inequality_result L611; solve_rational_inequality L688; solve_factored_expression_inequality L767; solve_rational_inequality L778.
- Scope/limit: Degree<=2 legacy; factored variant extends supported roots; parity from multiplicity and leading coefficients, original exclusions, interval endpoints.
- Classification: 2, 7, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::Inequality; school/solution; exact endpoints only.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ROOT-BRACKET — Sign-change bracket refinement

- Evidence: [crates/kernel/src/root_isolation.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/root_isolation.rs); refine_real_root_bracket, verify_root_refinement. refine_real_root_bracket L139; verify_root_refinement L219.
- Scope/limit: At least one root; not unique/exhaustive. Same signs inconclusive.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Legacy CLI/Python root-analysis tests.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ROOT-STURM — Sturm counts and complete square-free isolation

- Evidence: [crates/kernel/src/real_root_isolation.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/real_root_isolation.rs); isolate_real_roots, verify_real_root_isolation. roots L49; isolate_real_roots L225; verify_real_root_isolation L293.
- Scope/limit: Square-free Q[x], rational width, dyadic disjoint brackets; Sturm count on finite non-root endpoints; completeness verified by total count.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: CLI/Python isolate wrappers explicitly verify.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ANA-CONST — Bounded analytic constant identities

- Evidence: [crates/kernel/src/analytic_constants.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/analytic_constants.rs); rewrite_analytic_constant_once, verify_analytic_constant_rewrite. rewrite_analytic_constant_once L422; verify_analytic_constant_rewrite L466.
- Scope/limit: Exact one-step identities, not transcendental evaluation or branch inversion.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::EvaluateExact.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ANA-RADICAL — Principal square root and radical factor simplification

- Evidence: [crates/kernel/src/analytic_semantics.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/analytic_semantics.rs); principal_square_root, simplify_radical, verify_radical_simplification. principal_square_root L422; simplify_radical L1125; verify_radical_simplification L1157.
- Scope/limit: Real bound sources; sqrt(x²)=abs(x); exact rational root or small square extraction; no nested general grammar. Separate native factor/quotient contract.
- Classification: 2, 4, 8; static evidence, historical CI only.
- Public surface: sqrt school route; native factor API exposure unconfirmed except #6.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## ANA-POWER — Real power domain and local derivative

- Evidence: [crates/kernel/src/differentiate_expr/real_power.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/differentiate_expr/real_power.rs); differentiate_real_power, verify_real_power_derivative. derivative L130; differentiate_real_power L415; verify_real_power_derivative L474.
- Scope/limit: Separately bound operands; does not admit fractional/variable powers into DomainExpression.
- Classification: 2, 6, 8; static evidence, historical CI only.
- Public surface: unified solution power_domain/power_derivative.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CALC-DIFF — Symbolic differentiation

- Evidence: [crates/kernel/src/differentiate_expr.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/differentiate_expr.rs); SymbolicDerivative, verify_symbolic_derivative. derivative L94; SymbolicDerivative L109; derivative L127; verify_symbolic_derivative L537.
- Scope/limit: Sums/products/positive integer powers + admitted analytic chain rules; real log(abs(u)); general powers and standalone abs not generic.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::Differentiate; legacy and school.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CALC-RAT-DIFF — Rational calculus and quotient rule

- Evidence: [crates/kernel/src/calculus_rule_checks.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/calculus_rule_checks.rs); certify_rational_calculus, verify_rational_calculus, differentiate_rational_domain_expression. certify_rational_calculus L382; verify_rational_calculus L411; differentiate_rational_domain_expression L541.
- Scope/limit: Directional identity; candidate defined wherever original is; preserve holes; checked typed records.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: school/solution and Rust.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CALC-INT-POLY — Polynomial definite/indefinite integration

- Evidence: [crates/kernel/src/integration.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/integration.rs); integrate_polynomial, verify_polynomial_primitive, verify_definite_polynomial_integral. primitive L69; primitive L84; integrate_polynomial L217; verify_polynomial_primitive L287; verify_definite_polynomial_integral L295.
- Scope/limit: Q[x], constant zero; rational endpoints; no arbitrary constant object.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::Integrate and legacy.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CALC-INT-ANALYTIC — Elementary/polynomial analytic integration

- Evidence: [crates/kernel/src/elementary_integration.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/elementary_integration.rs); integrate_elementary_affine, integrate_polynomial_exponential, integrate_real_logarithmic. integrate_elementary_affine L409; integrate_polynomial_exponential L607; logarithmic L1126; integrate_real_logarithmic L1307.
- Scope/limit: Bounded affine sin/cos/exp, polynomial times exp/trig, polynomial substitution, real logarithmic; terms and source obligations.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: integration_dispatch/school routes; exact route coverage pending.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CALC-INT-PF — Two simple poles and certified double pole

- Evidence: [crates/kernel/src/elementary_integration/partial_fractions.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/elementary_integration/partial_fractions.rs); integrate_real_partial_fractions, integrate_real_repeated_pole, verify_real_repeated_pole_primitive. primitive L34; integrate_real_partial_fractions L116; primitive L236; pole L252; integrate_real_repeated_pole L300; verify_real_repeated_pole_primitive L353.
- Scope/limit: Rational real source, two simple rational poles or denominator a(x-r)^2; exact recomposition; not many poles/general irreducibles.
- Classification: 2, 5, 8; static evidence, historical CI only.
- Public surface: school/solution; repeated-pole strategy teaching.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## CALC-LIMIT — Rational, infinity, admitted analytic limits

- Evidence: [crates/kernel/src/limits.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/limits.rs); rational_expression_limit, rational_infinity_limit, analytic_limit_at. at L75; rational_expression_limit L307; rational_infinity_limit L552; analytic_limit_at L995.
- Scope/limit: Finite rational limit via local factorization/signs; rational infinity; shifted/scaled standard limits only. Removed point stays excluded.
- Classification: 2, 5, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::Limit and school infinity.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## TRIG-EXACT — Exact special angles

- Evidence: [crates/kernel/src/trigonometry.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/trigonometry.rs); evaluate_special_angle, verify_special_angle. evaluate_special_angle L215; verify_special_angle L310; verify L518; verify L686.
- Scope/limit: Typed real multiples of pi; exact roots, tangent poles; not numeric evaluator.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: ProblemOperation::EvaluateSpecialAngle.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## TRIG-PERIODIC — Bounded complete affine periodic families

- Evidence: [crates/kernel/src/trigonometry.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/trigonometry.rs); PeriodicTrigEquation::solve, verify. PeriodicTrigEquation L433; verify L518; solve L619; verify L686.
- Scope/limit: Principal special-angle ticks/12; reflection, period, tangent exclusions; general rational inverse angles unsupported.
- Classification: 2, 5, 8; static evidence, historical CI only.
- Public surface: school periodic and solution.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## LIN-MATRIX — Exact rational matrices and affine systems

- Evidence: [crates/kernel/src/exact_matrix.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/exact_matrix.rs); ExactMatrix, verify_matrix_inverse, verify_linear_system_vector. ExactMatrix L403; matrix L415; inverse L572; verify_matrix_inverse L682; verify_linear_system_vector L701.
- Scope/limit: Nonempty rectangular matrices; rational pivot elimination; separate linear_system_expr affine source restrictions.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust and legacy CLI/Python.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## LIN-VECTOR — Exact rational vector geometry

- Evidence: [crates/kernel/src/exact_matrix.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/exact_matrix.rs); ExactVector, verify_dot, verify_cross, verify_projection. ExactVector L92; dot L116; verify_dot L145; cross L207; verify_cross L228; verify_projection L284.
- Scope/limit: Dimensions 1–16 per #6; checked terms/partial sums; squared norm/distance, dot/cross/projection, orthogonality and parallel.
- Classification: 2, 4, 7; static evidence, historical CI only.
- Public surface: Native Rust reported; verify negative exposure by caller scan.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## SEQ-EXACT — AP/GP finite prefixes and parameter recovery

- Evidence: [crates/kernel/src/polynomial.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/polynomial.rs); ExactSequence, verify_prefix. ExactSequence L132; prefix L231; verify_prefix L262.
- Scope/limit: Q, max 128 terms, one-based; n=0 empty sum; recurrence checked by closed form; recover d from nth, r from first two.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: shared sequence JSON and CLI/Python.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## PROOF-GRAPH — Rule-specific evidence graph

- Evidence: [crates/kernel/src/proof_graph.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/proof_graph.rs); ProofGraph, verify_proof_graph. ProofGraph L133; verify_proof_graph L275.
- Scope/limit: Dependency checked equality graph; distribution/guarded cancellation; not universal logic.
- Classification: 2, 8; static evidence, historical CI only.
- Public surface: Rust + renderer.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## TEACH-RECORDS — Typed checked teaching strategy projection

- Evidence: [crates/kernel/src/step_records.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/step_records.rs); TeachingTrace, record_teaching_steps, verify_teaching_steps. teaching L791; TeachingTrace L985; record_teaching_steps L1218; verify_teaching_steps L1663.
- Scope/limit: Canonical replay of verified certificates, coverage scoped to strategy; no invented universal derivation.
- Classification: 2, 7, 8; static evidence, historical CI only.
- Public surface: solution v2; partial/unsupported not complete.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.

## API-RESULT — Typed result and v1/v2 JSON

- Evidence: [crates/kernel/src/problem_result.rs](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/crates/kernel/src/problem_result.rs); ProblemOperation, ProblemResult, dispatch_problem. ProblemOperation L46; ProblemResult L239; dispatch_problem L1281.
- Scope/limit: Explicit domain/outcome/restrictions/evidence/steps; immutable checked projection; alternative eligibility narrow.
- Classification: 2, 7; static evidence, historical CI only.
- Public surface: Rust, CLI/Python shared frontend.
- Next evidence: inspect full generator, verifier, negative caller search, resource boundary tests and actual teaching projection; consult test inventory.
