//! Mathematical algorithms, domain operations, verification, and derivation
//! generation for Mathematishia.
//!
//! This crate consumes semantic values from `mathema`; it does not own surface
//! parsing, user-facing formatting, or application interfaces.

use mathema::{Expr, ExprView, Symbol};

mod absolute_equations;
mod algebraic;
mod algebraic_extension;
mod analytic_constants;
mod analytic_semantics;
pub mod applied;
mod arithmetic_functions;
mod assumptions;
pub mod bareiss;
mod budget;
mod calculus_rule_checks;
mod certified_constants;
mod certified_interval;
mod checked_rational_arithmetic;
mod conditional_rewrite;
mod context;
mod derivation_render;
mod differentiate_expr;
pub mod discrete;
mod domain_operations;
pub mod dynamics;
mod elementary_arithmetic;
mod elementary_integration;
pub mod elliptic;
mod exact_matrix;
mod exact_scalar;
mod expand_polynomial;
mod extended_gcd;
mod extension_minimal;
mod finite_field;
mod finite_field_factorization;
pub mod gaussian;
pub mod gaussian_rational;
pub mod geometry;
mod groebner;
mod guarded_rewrite;
mod hensel_lift;
mod inequalities;
mod integer_congruence;
mod integer_factor_search;
mod integer_factorization;
mod integration;
mod integration_dispatch;
mod limits;
pub mod linear_certificates;
mod linear_system_expr;
pub mod logic;
mod modular_irreducibility;
mod modular_reconstruction;
pub mod modular_roots;
mod multivariate_derivation;
mod multivariate_division;
mod multivariate_expr;
mod multivariate_polynomial;
pub mod ode;
pub mod pell;
pub mod pocklington;
mod poly_convert;
mod poly_division;
mod polynomial;
mod polynomial_equation_dispatch;
mod polynomial_residue;
mod polynomial_solution_set;
mod prime_certificates;
mod problem_result;
pub use problem_result::operation_registry;
mod proof_graph;
mod quadratic;
mod quadratic_field;
mod quartic_factor;
mod radix_conversion;
mod rational_equation;
mod rational_expression;
mod rational_factorization;
mod rational_function;
mod rational_quadratic;
mod real_root_isolation;
mod root_isolation;
pub mod series;
pub mod smith;
mod solution_certificates;
mod solve_linear;
mod square_free;
pub mod statistics;
pub mod step_records;
mod sturm_count;
pub mod transforms;
mod trigonometry;
mod verification;

// Public types for opt-in, independently checked school mathematics strategies.
pub use absolute_equations::{
    GuardedAffine, PiecewiseAffine, PiecewiseBranch, PiecewiseCase, PiecewiseEquation,
    PiecewiseEquationError, PiecewiseEquationResult, PiecewiseInterval, PiecewiseSourceDomain,
    WeightedAbsoluteTerm,
};
pub use analytic_semantics::{
    PrincipalSquareRootClaim, PrincipalSquareRootValue, RadicalOperation,
    RadicalSimplificationClaim, RadicalSimplificationValue, RealAnalyticBranch,
    RealAnalyticDomainClaim, RealAnalyticOperation, RealAnalyticRequirement, ScaledRadical,
};
pub use differentiate_expr::real_power::{
    PowerDerivativeRequirement, RealPowerDerivative, RealPowerDerivativeBranch,
    RealPowerDerivativeError, RealPowerDerivativeEvidence,
};
pub use elementary_integration::logarithmic::LogarithmicPrimitive;
pub use elementary_integration::partial_fractions::{
    PartialFractionPrimitive, RepeatedPolePrimitive, SimplePoleTerm,
};
pub use elementary_integration::polynomial_analytic::{
    PolynomialSubstitutionPrimitive, PolynomialTrigonometricPrimitive, TrigonometricPartsStep,
};
pub use limits::{
    AnalyticFiniteLimit, AnalyticLimitError, AnalyticZeroLimit, InfinityEnd, LimitLeadingTerm,
    RationalInfinityLimit, StandardLimitRule,
};
pub use polynomial_equation_dispatch::{
    PatternExclusion, PolynomialLift, PolynomialLiftEvidence, PolynomialPatternResult,
    SchoolFactorResult, SchoolFactorRule, SchoolPolynomialResult,
};
pub use prime_certificates::{
    PrimeCertificate, PrimeError, PrimeOutcome, PrimePowerProof, classify_prime,
    verify_prime_outcome,
};
pub use problem_result::methods::{
    AlternativeError, AlternativeStatus, MethodEnvelope, MethodId, VerifiedAlternative,
};
pub use problem_result::{
    SchoolError, checked_infinity_json, checked_periodic_json, checked_piecewise_json,
    checked_school_json, checked_sqrt_json, checked_trig_identity_json,
};
pub use trigonometry::{
    PeriodicFamily, PeriodicParameter, PeriodicTrigCertificate, PeriodicTrigEquation,
    TrigIdentityCertificate,
};

pub use solution_certificates::{
    CertifiedSolutionSet, SolutionCertificateError, SolutionSetCertificate, certify_solution_set,
    verify_solution_set,
};

pub use absolute_equations::{
    AbsoluteAffine, AbsoluteCase, AbsoluteEquation, AbsoluteEquationError, AbsoluteEquationResult,
    AbsoluteExpression, AbsoluteInterval, AbsoluteSign, solve_absolute_equation,
    verify_absolute_equation,
};
pub use algebraic::{
    AlgebraicRootEvidence, AlgebraicRootResult, AlgebraicRootRule, AlgebraicRootSet,
    AlgebraicVerificationError, ExactQuadraticRoot, QuadraticBranch, verify_algebraic_roots,
};
pub use algebraic_extension::{
    AlgebraicExtensionElement, AlgebraicExtensionError, CertifiedAlgebraicField,
    verify_certified_algebraic_field,
};
pub use analytic_constants::{
    AnalyticConstantError, AnalyticConstantLimit, AnalyticConstantLimits, AnalyticConstantOutcome,
    AnalyticConstantRewrite, AnalyticConstantRule, AnalyticConstantUnsupported,
    rewrite_analytic_constant_once, verify_analytic_constant_rewrite,
};
pub use analytic_semantics::{
    DomainPreconditionError, DomainPreconditionReport, DomainPreconditionStatus,
    check_domain_preconditions,
};
pub use arithmetic_functions::{
    ArithmeticFunctionError, ArithmeticFunctions, arithmetic_functions, prime_sieve,
    verify_arithmetic_functions, verify_prime_sieve,
};
pub use assumptions::{AssumptionError, Assumptions, ConditionStatus};
pub use calculus_rule_checks::{
    RationalCalculusCertificate, RationalCalculusError, RationalCalculusRelation,
    certify_rational_calculus, verify_rational_calculus,
};
pub use certified_constants::{
    ArctanSeriesCertificate, LogEnclosure, PiEnclosure, log_near_one_enclosure, pi_enclosure,
    verify_log_near_one_enclosure, verify_pi_enclosure,
};
pub use certified_interval::{
    ExpEnclosure, IntervalError, IntervalOp, RationalInterval, SqrtEnclosure, exp_small_enclosure,
    interval_arithmetic, interval_reciprocal, sqrt_enclosure, verify_exp_small_enclosure,
    verify_interval_arithmetic, verify_interval_reciprocal, verify_sqrt_enclosure,
};
pub use checked_rational_arithmetic::{
    CheckedRationalError, CheckedRationalOp, checked_rational_arithmetic,
    verify_checked_rational_arithmetic,
};
pub use conditional_rewrite::{
    ConditionEvidence, ConditionalRewriteOutcome, ConditionalRewriteStep,
    ConditionalRewriteVerificationError, ConditionalRuleId, cancel_composite_inverse_once,
    verify_composite_inverse_step,
};
pub use context::{EvaluationContext, EvaluationError, ResourceLimitKind, ResourceLimits};
pub use derivation_render::{
    DerivationRenderError, RenderedClaim, RenderedConclusion, RenderedCondition,
    RenderedDerivation, RenderedLine, RenderedStatement, RenderedStep, render_linear_solution,
    render_proof_graph, render_symbolic_derivative,
};
pub use differentiate_expr::{
    DerivativeRuleId, DerivativeVerificationError, DifferentiationStep, SymbolicDerivative,
    SymbolicDifferentiationError, verify_symbolic_derivative,
};
pub use domain_operations::{
    DomainOperationError, DomainRewrite, DomainRewriteOutcome, rewrite_domain_once,
    substitute_domain,
};
pub use elementary_arithmetic::{
    ElementaryError, ElementaryOperation, ElementaryResult, evaluate_elementary, verify_elementary,
};
pub use elementary_integration::{
    ElementaryAntiderivative, ElementaryIntegrationError, ElementaryPrimitiveRule,
    PolynomialExponentialPrimitive,
};
pub use exact_matrix::{
    ExactMatrix, ExactVector, LinearSystemSolution, MatrixError, ReducedMatrix, VectorError,
    verify_linear_system_vector, verify_matrix_inverse,
};
pub use exact_scalar::{
    ExactRootError, IntegerNthRoot, RationalNthRoot, checked_rational_division, integer_nth_root,
    rational_nth_root, verify_checked_rational_division, verify_integer_nth_root,
    verify_rational_nth_root,
};
pub use expand_polynomial::{
    PolynomialExpansion, PolynomialExpansionError, PolynomialExpansionOutcome, expand_polynomial,
    verify_polynomial_expansion,
};
pub use extended_gcd::{
    EuclideanStep, ExtendedGcdResult, ExtendedGcdVerificationError, verify_extended_gcd,
};
pub use extension_minimal::verify_extension_minimal_polynomial;
pub use finite_field::extension as finite_extension;
pub use finite_field::{FiniteFieldError, FiniteFieldPolynomial, is_small_prime};
pub use finite_field_factorization::{
    FiniteFieldFactor, FiniteFieldFactorization, factor_finite_field,
    verify_finite_field_factorization,
};
pub use groebner::{
    GroebnerCertificate, GroebnerError, GroebnerPair, GroebnerReduction, IdealMembership,
    groebner_basis, groebner_basis_from_domain_expressions, ideal_membership,
    ideal_membership_from_domain_expressions, verify_groebner_basis,
    verify_groebner_basis_from_domain_expressions, verify_ideal_membership,
    verify_ideal_membership_from_domain_expressions,
};
pub use guarded_rewrite::{
    GuardedRewriteOutcome, GuardedRewriteStep, GuardedRewriteVerificationError, GuardedRuleId,
    cancel_symbol_inverse_once, verify_guarded_rewrite_step,
};
pub use hensel_lift::{
    HenselError, HenselPair, IntegerPolynomial, hensel_lift_pair, verify_hensel_pair,
};
pub use inequalities::{
    ComparisonOperator, InequalityCriticalPoint, InequalityError, InequalityResult, RealBound,
    RealInterval, solve_rational_inequality, verify_inequality_result,
};
pub use integer_congruence::{
    CrtStep, IntegerBezout, IntegerCongruence, IntegerCongruenceError, IntegerCrt, IntegerDivision,
    IntegerLinearSolutions, LinearDiophantine, ModularInverse, ModularPower, ModularPowerStep,
    integer_extended_gcd, integer_modular_inverse, integer_modular_power, solve_integer_crt,
    solve_linear_diophantine, verify_integer_bezout, verify_integer_crt,
    verify_integer_modular_inverse, verify_integer_modular_power, verify_linear_diophantine,
};
pub use integer_factor_search::{
    SearchFactorization, search_integer_factors, verify_search_factorization,
};
pub use integer_factorization::{
    IntegerFactorization, IntegerFactorizationError, IntegerPrimePower, factor_integer,
    verify_integer_factorization,
};
pub use integration::{DefinitePolynomialIntegral, IntegrationError, PolynomialPrimitive};
pub use integration_dispatch::{
    DispatchedAntiderivative, DispatchedDefiniteIntegral, IntegrationDispatchError,
    IntegrationTermEvidence,
};
pub use limits::{
    LimitDirection, LimitError, LimitFactor, LimitValue, LimitVerificationError, RationalLimit,
    verify_rational_limit,
};
pub use linear_system_expr::{
    ExpressionLinearSystemSet, ExpressionLinearSystemSolution, LinearSystemExprError,
    solve_linear_system_expr, verify_linear_system_expr,
};
pub use mathema::{DefinednessError, DomainExpression, definedness_obligations};
pub use modular_irreducibility::{
    ModularIrreducibilityCertificate, modular_irreducibility_witness, verify_modular_irreducibility,
};
pub use multivariate_derivation::{
    DivisionExplanationKind, DivisionExplanationLine, DivisionMonomialOrder, DivisionProduct,
    DivisionRecompositionClaim, DivisionReducedRemainderClaim, MultivariateDerivationError,
    MultivariateDivisionDerivation, render_multivariate_division, verify_multivariate_derivation,
};
pub use multivariate_division::{
    MultivariateDivision, MultivariateDivisionError, divide_multivariate,
    verify_multivariate_division,
};
pub use multivariate_expr::{DomainMultivariatePolynomial, MultivariateExprError};
pub use multivariate_polynomial::{MultivariateError, MultivariateLimits, MultivariatePolynomial};
pub use poly_convert::PolynomialConversionError;
pub use poly_division::ZeroPolynomialDivisor;
pub use polynomial::{
    ExactSequence, MAX_SEQUENCE_TERMS, RationalPolynomial, SequenceError, SequenceParameter,
    SequencePrefix,
};
pub use polynomial_equation_dispatch::{
    PolynomialEquationError, PolynomialEquationResult, solve_polynomial_equation,
    verify_polynomial_equation,
};
pub use polynomial_residue::{PolynomialResidue, ResidueError, verify_residue_product};
pub use polynomial_solution_set::{
    PartialPolynomialRootError, PartialPolynomialRootResult, PolynomialFactorRootEvidence,
    PolynomialRootMultiplicity, PolynomialZeroSet, solve_partial_polynomial_roots,
    verify_partial_polynomial_roots,
};
pub use problem_result::{
    CheckedBy, ExactAnswer, ProblemError, ProblemEvidence, ProblemOperation, ProblemOutcome,
    ProblemRequest, ProblemRestriction, ProblemResult, ProblemStatement, ProblemWireError,
    StepReference, UndefinedReason, UnsupportedReason, adapt_verified_problem, dispatch_problem,
};
pub use proof_graph::{
    ProofGraph, ProofGraphBuildError, ProofGraphVerificationError, ProofNode, ProofNodeId,
    ProofNodeKind, verify_proof_graph,
};
pub use quadratic::{
    QuadraticError, QuadraticResult, QuadraticRoots, QuadraticVerificationError,
    verify_quadratic_roots,
};
pub use quadratic_field::{
    QuadraticElement, QuadraticField, QuadraticFieldError, verify_quadratic_minimal_polynomial,
};
pub use radix_conversion::{
    RadixDigits, RadixError, RadixExpansion, expand_radix, parse_radix, verify_radix_expansion,
    verify_radix_value,
};
pub use rational_equation::{
    RationalEquationError, RationalEquationResult, RationalEquationSolution,
    RationalEquationVerificationError, verify_rational_equation,
};
pub use rational_expression::RationalExpressionError;
pub use rational_factorization::{
    FactorizationVerificationError, RationalFactor, RationalFactorization,
    RationalFactorizationError, verify_rational_factorization,
};
pub use rational_function::{RationalFunction, RationalFunctionError};
pub use rational_quadratic::{
    RationalQuadraticResult, RationalQuadraticRoots, verify_rational_quadratic_equation,
};
pub use real_root_isolation::{
    IsolatedRealRoot, RealRootIsolation, RealRootIsolationError, verify_real_root_isolation,
};
pub use root_isolation::{
    RootIntervalOutcome, RootRefinement, RootRefinementError, RootRefinementVerificationError,
    verify_root_refinement,
};
pub use solve_linear::{
    EquationRuleId, EquationStep, LinearSolution, LinearSolveError, LinearSolveResult,
    VerifiedCondition, solve_linear_equation,
};
pub use square_free::{
    SquareFreeDecomposition, SquareFreeError, SquareFreeFactor, SquareFreeVerificationError,
    verify_square_free_decomposition,
};
pub use sturm_count::{
    SturmCountCertificate, SturmCountError, SturmDivisionEvidence, SturmSign,
    SturmVerificationError, verify_sturm_count,
};
pub use trigonometry::{
    PartialTrigZeros, PiMultiple, SpecialAngleCertificate, SpecialAngleOutcome,
    TrigEquationUnsupported, TrigError, TrigFunction, TrigLimits, evaluate_special_angle,
    partial_trig_zeros, verify_special_angle,
};
pub use verification::{
    VerificationError, verify_distribution, verify_distribution_step, verify_equation_step,
    verify_linear_solution,
};

/// A stable identifier for a mathematical transformation rule.
///
/// Identifiers are documented names, not display text or runtime lookup keys.
/// Adding a rule requires assigning and documenting a new stable identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleId {
    /// The distributive law for a product over a sum.
    ///
    /// Stable identifier: `algebra.distribute_product_over_sum`.
    DistributeProductOverSum,
}

impl RuleId {
    /// Returns the stable identifier for this rule.
    pub const fn stable_id(self) -> &'static str {
        match self {
            Self::DistributeProductOverSum => "algebra.distribute_product_over_sum",
        }
    }
}

/// The mathematical relation asserted between a step's input and output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Relation {
    /// The expressions denote equal values within the rule's documented scope.
    Equal,
    /// The equations have exactly the same solution set in the documented domain.
    Equivalent,
    /// The result is a formal derivative of the input in the selected variable.
    DerivativeOf,
}

/// A single structured transformation step with a typed mathematical justification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivationStep {
    before: Expr,
    after: Expr,
    rule: RuleId,
    relation: Relation,
}

impl DerivationStep {
    /// Returns the expression before the transformation.
    pub fn before(&self) -> &Expr {
        &self.before
    }

    /// Returns the expression after the transformation.
    pub fn after(&self) -> &Expr {
        &self.after
    }

    /// Returns the rule applied by this step.
    pub const fn rule(&self) -> RuleId {
        self.rule
    }

    /// Returns the relation between the before and after expressions.
    pub const fn relation(&self) -> Relation {
        self.relation
    }
}

/// Applies one distributive-law step to a top-level product containing a sum.
///
/// If `expr` is a top-level `Mul` with at least one `Add` factor, the first such
/// factor in the existing canonical child order is selected. The remaining
/// factors form `R`, and `R * (t1 + ... + tn)` becomes `R*t1 + ... + R*tn`.
/// Results are rebuilt only through `Expr::mul` and `Expr::add`, so their
/// existing scalar folding and canonical ordering apply.
///
/// Nested factors are not inspected or rewritten, and the transformation is
/// applied exactly once rather than repeatedly. If `expr` is not a `Mul` or has
/// no `Add` factor, this returns `None`.
///
/// This rule operates on Mathematishia's commutative scalar-expression
/// semantics. It is an unconditional formal identity; its side conditions are
/// vacuous. Future conditional rules must explicitly represent their
/// obligations rather than relying on prose.
pub fn distribute_product_once(expr: &Expr) -> Option<DerivationStep> {
    let ExprView::Mul(factors) = expr.view() else {
        return None;
    };
    let (selected, terms) = factors
        .iter()
        .enumerate()
        .find_map(|(index, factor)| match factor.view() {
            ExprView::Add(terms) => Some((index, terms)),
            _ => None,
        })?;

    let mut remaining = Vec::with_capacity(factors.len() - 1);
    remaining.extend(factors[..selected].iter().cloned());
    remaining.extend(factors[selected + 1..].iter().cloned());

    let after = Expr::add(terms.iter().map(|term| {
        Expr::mul(
            remaining
                .iter()
                .cloned()
                .chain(std::iter::once(term.clone())),
        )
    }));

    Some(DerivationStep {
        before: expr.clone(),
        after,
        rule: RuleId::DistributeProductOverSum,
        relation: Relation::Equal,
    })
}

/// The outcome of a bounded sequence of distributive-law steps.
///
/// Completion only means that no eligible distribution remains under the
/// supported Add/Mul traversal. Powers are intentionally not traversed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DistributionResult {
    result: Expr,
    steps: Vec<DerivationStep>,
    complete: bool,
}

impl DistributionResult {
    /// Returns the expression after the recorded steps.
    pub fn result(&self) -> &Expr {
        &self.result
    }

    /// Returns consecutive equality-preserving steps, in application order.
    pub fn steps(&self) -> &[DerivationStep] {
        &self.steps
    }

    /// Reports whether further distribution is available in the supported scope.
    pub const fn is_complete(&self) -> bool {
        self.complete
    }

    pub(crate) fn from_parts(result: Expr, steps: Vec<DerivationStep>, complete: bool) -> Self {
        Self {
            result,
            steps,
            complete,
        }
    }
}

/// Applies one distributive law at the root or first eligible nested location.
///
/// Root-level products take priority. Otherwise Add/Mul children are searched
/// depth-first in their canonical order. Powers are not traversed. The returned
/// step describes the entire expression before and after the one local change.
pub fn distribute_first_once(expr: &Expr) -> Option<DerivationStep> {
    if let Some(step) = distribute_product_once(expr) {
        return Some(step);
    }

    let (children, is_sum) = match expr.view() {
        ExprView::Add(children) => (children, true),
        ExprView::Mul(children) => (children, false),
        _ => return None,
    };

    for (index, child) in children.iter().enumerate() {
        if let Some(inner) = distribute_first_once(child) {
            let updated = children.iter().enumerate().map(|(position, original)| {
                if position == index {
                    inner.after().clone()
                } else {
                    original.clone()
                }
            });
            let after = if is_sum {
                Expr::add(updated)
            } else {
                Expr::mul(updated)
            };
            return Some(DerivationStep {
                before: expr.clone(),
                after,
                rule: inner.rule(),
                relation: inner.relation(),
            });
        }
    }

    None
}

fn has_distributive_work(expr: &Expr) -> bool {
    match expr.view() {
        ExprView::Add(children) => children.iter().any(has_distributive_work),
        ExprView::Mul(factors) => {
            factors
                .iter()
                .any(|factor| matches!(factor.view(), ExprView::Add(_)))
                || factors.iter().any(has_distributive_work)
        }
        ExprView::Integer(_)
        | ExprView::Rational(_)
        | ExprView::Symbol(_)
        | ExprView::Pow { .. }
        | ExprView::Function { .. } => false,
    }
}

/// Applies at most max_steps distributive-law steps and preserves their chain.
///
/// A zero budget leaves the input unchanged. A completed result has no further
/// eligible distribution under the Add/Mul traversal, but is not necessarily
/// mathematically simplified. The step count does not bound expression size,
/// memory consumption, or recursion depth.
pub fn expand_distributively(expr: &Expr, max_steps: usize) -> DistributionResult {
    let mut current = expr.clone();
    let mut steps = Vec::new();

    for _ in 0..max_steps {
        let Some(step) = distribute_first_once(&current) else {
            return DistributionResult {
                result: current,
                steps,
                complete: true,
            };
        };
        current = step.after().clone();
        steps.push(step);
    }

    DistributionResult {
        complete: !has_distributive_work(&current),
        result: current,
        steps,
    }
}

/// Replaces every free occurrence of `symbol` with `replacement`.
///
/// Scalars are unchanged; non-target symbols are unchanged; the target symbol
/// returns `replacement` exactly as supplied. Composite expressions recurse
/// over the original children only and rebuild through the canonical `Expr`
/// constructors, so existing normalization may fold the result. The
/// replacement itself is never rescanned, making substitution single-pass.
pub fn substitute_symbol(expr: &Expr, symbol: &Symbol, replacement: &Expr) -> Expr {
    expr.substitute(symbol, replacement)
}

#[cfg(test)]
mod verification_adversarial_tests {
    use super::*;

    #[test]
    fn rejects_a_forged_distribution_and_false_completion_flag() {
        let variable = Expr::from(Symbol::new("x").unwrap());
        let before = Expr::mul([variable.clone(), Expr::add([variable, Expr::from(1)])]);
        let fake = DerivationStep {
            before: before.clone(),
            after: Expr::from(42),
            rule: RuleId::DistributeProductOverSum,
            relation: Relation::Equal,
        };
        assert_eq!(
            verify_distribution_step(&fake),
            Err(VerificationError::InvalidStep)
        );
        let false_completion = DistributionResult {
            result: before.clone(),
            steps: Vec::new(),
            complete: true,
        };
        assert_eq!(
            verify_distribution(&before, &false_completion),
            Err(VerificationError::IncorrectCompleteness)
        );
        let forged_chain = DistributionResult {
            result: Expr::from(42),
            steps: vec![fake],
            complete: true,
        };
        assert_eq!(
            verify_distribution(&before, &forged_chain),
            Err(VerificationError::InvalidStep)
        );
    }
}
