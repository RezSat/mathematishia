//! Typed, bounded projections of independently checked mathematical evidence.
//!
//! Records are not certificates on their own. Verification requires the
//! original source and rule-specific evidence, never a display string.

pub mod division_trace;
pub mod quadratic;

use std::{error::Error, fmt};

use mathema::{
    Condition, DomainExpression, Equation, Expr, ExprView, Integer, ScalarDomain, Symbol,
    definedness_obligations_in_domain,
};

use crate::budget::WorkBudget;
use crate::{
    Assumptions, ConditionStatus, DerivativeRuleId, DistributionResult, DomainPreconditionStatus,
    EquationRuleId, EvaluationContext, EvaluationError, LinearSolution, LinearSolveResult,
    MultivariateDivision, MultivariateDivisionError, MultivariateLimits, MultivariatePolynomial,
    RationalPolynomial, Relation, ResourceLimits, RuleId, SymbolicDerivative, VerifiedCondition,
    check_domain_preconditions, verify_distribution, verify_linear_solution,
    verify_multivariate_division,
};

const MAX_STEPS: usize = 128;
const MAX_NODES: usize = 8_192;
const MAX_TREE_NODES: usize = 128;
const MAX_CONDITIONS: usize = 32;
const MAX_NAME_BYTES: usize = 256;
const MAX_WORK: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepLimits {
    pub max_steps: usize,
    pub max_nodes: usize,
    pub max_work_units: u64,
}

impl Default for StepLimits {
    fn default() -> Self {
        Self {
            max_steps: MAX_STEPS,
            max_nodes: MAX_NODES,
            max_work_units: MAX_WORK,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepRule {
    Distribution(RuleId),
    Equation(EquationRuleId),
    Derivative(DerivativeRuleId),
    PolynomialDivision,
    MultivariateDivision,
}

impl StepRule {
    pub const fn stable_id(self) -> &'static str {
        match self {
            Self::Distribution(rule) => rule.stable_id(),
            Self::Equation(rule) => rule.stable_id(),
            Self::Derivative(rule) => rule.stable_id(),
            Self::PolynomialDivision => "polynomial.division_recomposition",
            Self::MultivariateDivision => "polynomial.ordered_division_recomposition",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepEvidenceSource {
    Distribution(usize),
    Linear(usize),
    Derivative(usize),
    PolynomialDivisionFinal,
    MultivariateDivisionFinal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepCondition {
    /// An index into the original source conditions, not a proved fact.
    Source(usize),
    /// An exact nonzero coefficient checked by the equation verifier.
    Proven(VerifiedCondition),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepClaim {
    Equal {
        before: Expr,
        after: Expr,
    },
    Equivalent {
        before: Equation,
        after: Equation,
        variable: Symbol,
    },
    DerivativeOf {
        before: Expr,
        after: Expr,
        variable: Symbol,
    },
    /// A final recomposition with remainder degree smaller than the divisor.
    PolynomialDivision {
        dividend: RationalPolynomial,
        divisor: RationalPolynomial,
        quotient: RationalPolynomial,
        remainder: RationalPolynomial,
    },
    /// Exact recomposition and a reduced remainder, not a unique normal form.
    MultivariateDivision {
        dividend: MultivariatePolynomial,
        ordered_divisors: Vec<MultivariatePolynomial>,
        quotients: Vec<MultivariatePolynomial>,
        remainder: MultivariatePolynomial,
    },
}

impl StepClaim {
    pub const fn relation(&self) -> Relation {
        match self {
            Self::Equal { .. }
            | Self::PolynomialDivision { .. }
            | Self::MultivariateDivision { .. } => Relation::Equal,
            Self::Equivalent { .. } => Relation::Equivalent,
            Self::DerivativeOf { .. } => Relation::DerivativeOf,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepRecord {
    pub index: usize,
    pub claim: StepClaim,
    pub rule: StepRule,
    /// Earlier record indices, in operand order for derivative rules.
    pub premises: Vec<usize>,
    pub conditions: Vec<StepCondition>,
    pub evidence: StepEvidenceSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepConclusion {
    Distribution {
        original: Expr,
        result: Expr,
        complete: bool,
    },
    Linear {
        original: Equation,
        variable: Symbol,
        solution: LinearSolution,
    },
    Derivative {
        original: Expr,
        variable: Symbol,
        result: Expr,
    },
    FinalDivision,
}

/// Output-only structural records. Public fields remain untrusted until
/// checked against the original evidence with verify_step_records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepRecords {
    pub domain: ScalarDomain,
    pub source_conditions: Vec<Condition>,
    pub steps: Vec<StepRecord>,
    pub conclusion: StepConclusion,
}

/// The source is supplied separately from the claimed result. Native
/// polynomial inputs denote unrestricted Q-polynomials; parsed expressions
/// must retain their original DomainExpression before normalization.
#[derive(Clone, Copy, Debug)]
pub enum StepEvidence<'a> {
    Distribution {
        source: &'a DomainExpression,
        domain: ScalarDomain,
        result: &'a DistributionResult,
    },
    Linear {
        left: &'a DomainExpression,
        right: &'a DomainExpression,
        variable: &'a Symbol,
        result: &'a LinearSolveResult,
    },
    Derivative {
        source: &'a DomainExpression,
        domain: ScalarDomain,
        variable: &'a Symbol,
        result: &'a SymbolicDerivative,
    },
    PolynomialDivision {
        dividend: &'a RationalPolynomial,
        divisor: &'a RationalPolynomial,
        quotient: &'a RationalPolynomial,
        remainder: &'a RationalPolynomial,
    },
    MultivariateDivision {
        dividend: &'a MultivariatePolynomial,
        divisors: &'a [MultivariatePolynomial],
        result: &'a MultivariateDivision,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepRecordError {
    ResourceLimit,
    SourceMismatch,
    UnsupportedDomain,
    InvalidDomain,
    InvalidEvidence,
    InvalidRecord,
    Evaluation(EvaluationError),
    Multivariate(MultivariateDivisionError),
}

impl fmt::Display for StepRecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ResourceLimit => f.write_str("step record resource limit exceeded"),
            Self::SourceMismatch => f.write_str("evidence does not match the original source"),
            Self::UnsupportedDomain => f.write_str("unsupported derivation domain"),
            Self::InvalidDomain => f.write_str("missing or refuted domain obligations"),
            Self::InvalidEvidence => f.write_str("invalid mathematical evidence"),
            Self::InvalidRecord => f.write_str("record does not match checked evidence"),
            Self::Evaluation(error) => write!(f, "{error}"),
            Self::Multivariate(error) => write!(f, "{error}"),
        }
    }
}

impl Error for StepRecordError {}

impl From<EvaluationError> for StepRecordError {
    fn from(error: EvaluationError) -> Self {
        match error {
            EvaluationError::Limit(_) => Self::ResourceLimit,
            _ => Self::Evaluation(error),
        }
    }
}

impl From<MultivariateDivisionError> for StepRecordError {
    fn from(error: MultivariateDivisionError) -> Self {
        Self::Multivariate(error)
    }
}

type RecordResult<T> = Result<T, StepRecordError>;

struct Budget {
    nodes: usize,
    steps: usize,
    context: EvaluationContext,
    work: WorkBudget,
}

impl Budget {
    fn new(limits: StepLimits) -> Self {
        let resources = ResourceLimits {
            max_expression_nodes: MAX_TREE_NODES,
            max_expression_depth: 32,
            max_scalar_bits: 256,
            max_intermediate_scalar_bits: 4_096,
            max_work_units: limits.max_work_units.min(MAX_WORK),
            ..ResourceLimits::default()
        };
        Self {
            nodes: limits.max_nodes.min(MAX_NODES),
            steps: limits.max_steps.min(MAX_STEPS),
            context: EvaluationContext::new(resources),
            work: WorkBudget::new(resources),
        }
    }

    fn consume(&mut self, count: usize) -> RecordResult<()> {
        self.nodes = self
            .nodes
            .checked_sub(count)
            .ok_or(StepRecordError::ResourceLimit)?;
        self.work.charge(count as u64)?;
        Ok(())
    }

    fn check_steps(&self, count: usize) -> RecordResult<()> {
        if count > self.steps {
            Err(StepRecordError::ResourceLimit)
        } else {
            Ok(())
        }
    }

    fn expression(&mut self, expression: &Expr) -> RecordResult<u64> {
        let mut pending = vec![(expression, 1_usize)];
        let mut count = 0_u64;
        while let Some((node, depth)) = pending.pop() {
            self.consume(1)?;
            count += 1;
            if depth > 32 || count > MAX_TREE_NODES as u64 {
                return Err(StepRecordError::ResourceLimit);
            }
            match node.view() {
                ExprView::Symbol(symbol) => check_name(symbol)?,
                ExprView::Function { name, argument } => {
                    check_name(name)?;
                    pending.push((argument, depth + 1));
                }
                ExprView::Add(children) | ExprView::Mul(children) => {
                    if children.len() > MAX_TREE_NODES.saturating_sub(pending.len()) {
                        return Err(StepRecordError::ResourceLimit);
                    }
                    pending.extend(children.iter().map(|child| (child, depth + 1)));
                }
                ExprView::Pow { base, exponent } => {
                    if let ExprView::Integer(value) = exponent.view()
                        && (value > &Integer::from(32) || value < &Integer::from(-32))
                    {
                        return Err(StepRecordError::ResourceLimit);
                    }
                    pending.push((base, depth + 1));
                    pending.push((exponent, depth + 1));
                }
                _ => {}
            }
        }
        self.context.check_expression(expression)?;
        Ok(count)
    }

    fn polynomial(&mut self, value: &RationalPolynomial) -> RecordResult<()> {
        self.context.check_polynomial(value)?;
        self.consume(value.coefficients().len())
    }

    fn equation(&mut self, equation: &Equation, variable: &Symbol) -> RecordResult<()> {
        for side in [equation.left(), equation.right()] {
            self.expression(side)?;
            let converted = self.work.convert(side, variable)?;
            self.context.check_polynomial(&converted)?;
        }
        Ok(())
    }

    fn multivariate(&mut self, value: &MultivariatePolynomial) -> RecordResult<()> {
        if value.variables().len() > 8
            || value.terms().len() > 64
            || value.total_degree().is_some_and(|degree| degree > 32)
        {
            return Err(StepRecordError::ResourceLimit);
        }
        for symbol in value.variables() {
            check_name(symbol)?;
        }
        self.consume(value.variables().len() + value.terms().len())?;
        for coefficient in value.terms().values() {
            self.context.check_rational(coefficient)?;
        }
        Ok(())
    }
}

fn check_name(symbol: &Symbol) -> RecordResult<()> {
    if symbol.name().len() > MAX_NAME_BYTES {
        Err(StepRecordError::ResourceLimit)
    } else {
        Ok(())
    }
}

fn source_assumptions(
    source: &DomainExpression,
    domain: ScalarDomain,
    budget: &mut Budget,
) -> RecordResult<Assumptions> {
    if !matches!(domain, ScalarDomain::Real | ScalarDomain::Complex) {
        return Err(StepRecordError::UnsupportedDomain);
    }
    if source.conditions().len() > MAX_CONDITIONS {
        return Err(StepRecordError::ResourceLimit);
    }
    budget.expression(source.expression())?;
    for condition in source.conditions() {
        budget.expression(condition.expression())?;
    }
    let assumptions = Assumptions::from_conditions(source.conditions().iter().cloned())
        .map_err(|_| StepRecordError::InvalidDomain)?;
    let report = check_domain_preconditions(source, domain, &assumptions)
        .map_err(|_| StepRecordError::InvalidDomain)?;
    if matches!(
        report.status(),
        DomainPreconditionStatus::Blocked | DomainPreconditionStatus::Refuted
    ) {
        return Err(StepRecordError::InvalidDomain);
    }
    Ok(assumptions)
}

fn check_definedness(
    expression: &Expr,
    domain: ScalarDomain,
    assumptions: &Assumptions,
) -> RecordResult<()> {
    let required = definedness_obligations_in_domain(expression, MAX_TREE_NODES, domain)
        .map_err(|_| StepRecordError::InvalidDomain)?;
    if required.len() > MAX_CONDITIONS {
        return Err(StepRecordError::ResourceLimit);
    }
    if required.iter().any(|condition| {
        !matches!(
            assumptions.assess(condition),
            ConditionStatus::Proven | ConditionStatus::Assumed
        )
    }) {
        return Err(StepRecordError::InvalidDomain);
    }
    Ok(())
}

fn source_conditions(source: &DomainExpression) -> Vec<StepCondition> {
    (0..source.conditions().len())
        .map(StepCondition::Source)
        .collect()
}

fn previous(index: usize) -> Vec<usize> {
    index.checked_sub(1).into_iter().collect()
}

fn distribution(
    source: &DomainExpression,
    domain: ScalarDomain,
    result: &DistributionResult,
    budget: &mut Budget,
) -> RecordResult<StepRecords> {
    budget.check_steps(result.steps().len())?;
    let assumptions = source_assumptions(source, domain, budget)?;
    for step in result.steps() {
        let size = budget.expression(step.before())?;
        budget.work.charge(size.saturating_pow(3))?;
        budget.expression(step.after())?;
        check_definedness(step.before(), domain, &assumptions)?;
        check_definedness(step.after(), domain, &assumptions)?;
    }
    let size = budget.expression(result.result())?;
    budget.work.charge(size.saturating_pow(3))?;
    check_definedness(result.result(), domain, &assumptions)?;
    verify_distribution(source.expression(), result)
        .map_err(|_| StepRecordError::InvalidEvidence)?;
    let steps = result
        .steps()
        .iter()
        .enumerate()
        .map(|(index, step)| StepRecord {
            index,
            claim: StepClaim::Equal {
                before: step.before().clone(),
                after: step.after().clone(),
            },
            rule: StepRule::Distribution(step.rule()),
            premises: previous(index),
            conditions: source_conditions(source),
            evidence: StepEvidenceSource::Distribution(index),
        })
        .collect();
    Ok(StepRecords {
        domain,
        source_conditions: source.conditions().to_vec(),
        steps,
        conclusion: StepConclusion::Distribution {
            original: source.expression().clone(),
            result: result.result().clone(),
            complete: result.is_complete(),
        },
    })
}

fn linear(
    left: &DomainExpression,
    right: &DomainExpression,
    variable: &Symbol,
    result: &LinearSolveResult,
    budget: &mut Budget,
) -> RecordResult<StepRecords> {
    budget.check_steps(result.steps().len())?;
    if !left.conditions().is_empty() || !right.conditions().is_empty() {
        return Err(StepRecordError::UnsupportedDomain);
    }
    check_name(variable)?;
    budget.expression(left.expression())?;
    budget.expression(right.expression())?;
    if result.original().left() != left.expression()
        || result.original().right() != right.expression()
    {
        return Err(StepRecordError::SourceMismatch);
    }
    budget.equation(result.original(), variable)?;
    budget.polynomial(result.residual())?;
    for step in result.steps() {
        budget.equation(step.before(), variable)?;
        budget.equation(step.after(), variable)?;
        if let Some(VerifiedCondition::Nonzero(value)) = step.verified_condition() {
            budget.context.check_rational(value)?;
        }
    }
    if let LinearSolution::Unique(value) = result.solution() {
        budget.context.check_rational(value)?;
    }
    verify_linear_solution(result, variable).map_err(|_| StepRecordError::InvalidEvidence)?;
    let steps = result
        .steps()
        .iter()
        .enumerate()
        .map(|(index, step)| StepRecord {
            index,
            claim: StepClaim::Equivalent {
                before: step.before().clone(),
                after: step.after().clone(),
                variable: variable.clone(),
            },
            rule: StepRule::Equation(step.rule()),
            premises: previous(index),
            conditions: step
                .verified_condition()
                .cloned()
                .map(StepCondition::Proven)
                .into_iter()
                .collect(),
            evidence: StepEvidenceSource::Linear(index),
        })
        .collect();
    Ok(StepRecords {
        domain: ScalarDomain::Rational,
        source_conditions: Vec::new(),
        steps,
        conclusion: StepConclusion::Linear {
            original: result.original().clone(),
            variable: variable.clone(),
            solution: result.solution().clone(),
        },
    })
}

fn derivative(
    source: &DomainExpression,
    domain: ScalarDomain,
    variable: &Symbol,
    result: &SymbolicDerivative,
    budget: &mut Budget,
) -> RecordResult<StepRecords> {
    budget.check_steps(result.steps().len())?;
    let assumptions = source_assumptions(source, domain, budget)?;
    check_name(variable)?;
    if result.original() != source.expression()
        || result.variable() != variable
        || result.domain() != Some(domain)
        || result.conditions() != source.conditions()
    {
        return Err(StepRecordError::SourceMismatch);
    }
    budget.expression(result.derivative())?;
    for step in result.steps() {
        let size = budget.expression(step.before())?;
        budget.work.charge(size.saturating_pow(2))?;
        budget.expression(step.derivative())?;
        check_definedness(step.before(), domain, &assumptions)?;
        check_definedness(step.derivative(), domain, &assumptions)?;
    }
    result
        .verify_against_source(source, variable, domain)
        .map_err(|_| StepRecordError::InvalidEvidence)?;

    let mut roots: Vec<usize> = Vec::new();
    let mut steps = Vec::with_capacity(result.steps().len());
    for (index, step) in result.steps().iter().enumerate() {
        let operands: Vec<&Expr> = match step.before().view() {
            ExprView::Add(children) | ExprView::Mul(children) => children.iter().collect(),
            ExprView::Pow { base, .. } => vec![base],
            ExprView::Function { name, argument } => {
                if name.name() == "log"
                    && let ExprView::Function {
                        name,
                        argument: inner,
                    } = argument.view()
                    && name.name() == "abs"
                {
                    vec![inner]
                } else {
                    vec![argument]
                }
            }
            _ => Vec::new(),
        };
        let arity = operands.len();
        let start = roots
            .len()
            .checked_sub(arity)
            .ok_or(StepRecordError::InvalidEvidence)?;
        let premises = roots.split_off(start);
        if premises
            .iter()
            .zip(operands)
            .any(|(&index, operand)| result.steps()[index].before() != operand)
        {
            return Err(StepRecordError::InvalidEvidence);
        }
        steps.push(StepRecord {
            index,
            claim: StepClaim::DerivativeOf {
                before: step.before().clone(),
                after: step.derivative().clone(),
                variable: variable.clone(),
            },
            rule: StepRule::Derivative(step.rule()),
            premises,
            conditions: source_conditions(source),
            evidence: StepEvidenceSource::Derivative(index),
        });
        roots.push(index);
    }
    if roots.len() != 1 {
        return Err(StepRecordError::InvalidEvidence);
    }
    Ok(StepRecords {
        domain,
        source_conditions: source.conditions().to_vec(),
        steps,
        conclusion: StepConclusion::Derivative {
            original: source.expression().clone(),
            variable: variable.clone(),
            result: result.derivative().clone(),
        },
    })
}

fn division_record(claim: StepClaim, rule: StepRule, evidence: StepEvidenceSource) -> StepRecords {
    StepRecords {
        domain: ScalarDomain::Rational,
        source_conditions: Vec::new(),
        steps: vec![StepRecord {
            index: 0,
            claim,
            rule,
            premises: Vec::new(),
            conditions: Vec::new(),
            evidence,
        }],
        conclusion: StepConclusion::FinalDivision,
    }
}

fn polynomial_division(
    dividend: &RationalPolynomial,
    divisor: &RationalPolynomial,
    quotient: &RationalPolynomial,
    remainder: &RationalPolynomial,
    budget: &mut Budget,
) -> RecordResult<StepRecords> {
    budget.check_steps(1)?;
    for polynomial in [dividend, divisor, quotient, remainder] {
        budget.polynomial(polynomial)?;
    }
    let degree = divisor
        .degree()
        .ok_or(StepRecordError::Evaluation(EvaluationError::DivisionByZero))?;
    if remainder.degree().is_some_and(|value| value >= degree) {
        return Err(StepRecordError::InvalidEvidence);
    }
    let product = budget.work.multiply(divisor, quotient)?;
    if &budget.work.add(&product, remainder)? != dividend {
        return Err(StepRecordError::InvalidEvidence);
    }
    Ok(division_record(
        StepClaim::PolynomialDivision {
            dividend: dividend.clone(),
            divisor: divisor.clone(),
            quotient: quotient.clone(),
            remainder: remainder.clone(),
        },
        StepRule::PolynomialDivision,
        StepEvidenceSource::PolynomialDivisionFinal,
    ))
}

fn multivariate_division(
    dividend: &MultivariatePolynomial,
    divisors: &[MultivariatePolynomial],
    result: &MultivariateDivision,
    budget: &mut Budget,
) -> RecordResult<StepRecords> {
    budget.check_steps(1)?;
    if divisors.len() > 8 {
        return Err(StepRecordError::ResourceLimit);
    }
    if result.quotients().len() != divisors.len() {
        return Err(StepRecordError::InvalidEvidence);
    }
    budget.multivariate(dividend)?;
    budget.multivariate(result.remainder())?;
    for polynomial in divisors.iter().chain(result.quotients()) {
        budget.multivariate(polynomial)?;
    }
    let limits = MultivariateLimits {
        max_variables: 8,
        max_terms: 64,
        max_input_terms: 4_096,
        max_total_degree: 32,
        max_scalar_bits: 4_096,
        max_work_units: budget.context.limits().max_work_units.min(250_000),
    };
    for (divisor, quotient) in divisors.iter().zip(result.quotients()) {
        let terms = divisor.terms().len() * quotient.terms().len();
        budget.work.charge(8 * (terms as u64 + 64))?;
    }
    if !verify_multivariate_division(dividend, divisors, result, limits)? {
        return Err(StepRecordError::InvalidEvidence);
    }
    Ok(division_record(
        StepClaim::MultivariateDivision {
            dividend: dividend.clone(),
            ordered_divisors: divisors.to_vec(),
            quotients: result.quotients().to_vec(),
            remainder: result.remainder().clone(),
        },
        StepRule::MultivariateDivision,
        StepEvidenceSource::MultivariateDivisionFinal,
    ))
}

/// Checks original evidence and returns its bounded, deterministic traversal.
/// Division certificates expose final claims only, not a reduction history.
pub fn record_steps(
    evidence: StepEvidence<'_>,
    limits: StepLimits,
) -> Result<StepRecords, StepRecordError> {
    let mut budget = Budget::new(limits);
    match evidence {
        StepEvidence::Distribution {
            source,
            domain,
            result,
        } => distribution(source, domain, result, &mut budget),
        StepEvidence::Linear {
            left,
            right,
            variable,
            result,
        } => linear(left, right, variable, result, &mut budget),
        StepEvidence::Derivative {
            source,
            domain,
            variable,
            result,
        } => derivative(source, domain, variable, result, &mut budget),
        StepEvidence::PolynomialDivision {
            dividend,
            divisor,
            quotient,
            remainder,
        } => polynomial_division(dividend, divisor, quotient, remainder, &mut budget),
        StepEvidence::MultivariateDivision {
            dividend,
            divisors,
            result,
        } => multivariate_division(dividend, divisors, result, &mut budget),
    }
}

/// Rechecks the mathematical certificate with its independent verifier and
/// compares every structural field, including order and premise references.
pub fn verify_step_records(
    evidence: StepEvidence<'_>,
    claimed: &StepRecords,
    limits: StepLimits,
) -> Result<(), StepRecordError> {
    if claimed.steps.len() > limits.max_steps.min(MAX_STEPS)
        || claimed.source_conditions.len() > MAX_CONDITIONS
    {
        return Err(StepRecordError::ResourceLimit);
    }
    let expected = record_steps(evidence, limits)?;
    if &expected == claimed {
        Ok(())
    } else {
        Err(StepRecordError::InvalidRecord)
    }
}

pub mod teaching {
    //! Source-bound teaching records for checked school strategies.
    //!
    //! Completeness describes the stated strategy, not the internal arithmetic
    //! or factor-search algorithm. No record is a standalone certificate.

    use mathema::{DomainExpression, Integer, Rational, ScalarDomain, Symbol};

    use super::{Budget, RecordResult, StepLimits, StepRecordError, check_name, previous};
    use crate::polynomial_equation_dispatch::PolynomialEquationError;
    use crate::{
        AlgebraicRootEvidence, AlgebraicRootResult, AlgebraicRootSet, CertifiedSolutionSet,
        ComparisonOperator, ExactQuadraticRoot, InequalityCriticalPoint, InequalityError,
        InequalityResult, PolynomialLift, PolynomialLiftEvidence, PolynomialRootMultiplicity,
        PolynomialZeroSet, RationalCalculusCertificate, RationalCalculusError,
        RationalCalculusRelation, RationalFunction, RationalPolynomial, RealBound, RealInterval,
        SchoolFactorRule, SchoolPolynomialResult, certify_rational_calculus,
        verify_rational_calculus,
    };

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TeachingCoverage {
        CheckedFinalAnswer,
        LocalEvidence,
        PartialTrace,
        CompleteTrace,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum TeachingSource {
        Polynomial {
            left: DomainExpression,
            right: DomainExpression,
            variable: Symbol,
            domain: ScalarDomain,
        },
        RepeatedPoleIntegral {
            source: DomainExpression,
            variable: Symbol,
        },
        RationalDerivative {
            source: DomainExpression,
            variable: Symbol,
        },
        Inequality {
            left: DomainExpression,
            right: DomainExpression,
            variable: Symbol,
            comparison: ComparisonOperator,
        },
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TeachingRule {
        EquationResidual,
        LinearIsolation,
        CompleteSquare,
        RepeatedPoleDecomposition,
        RepeatedPolePrimitive,
        PowerSubstitution,
        OuterRoots,
        Lift,
        Factorization(SchoolFactorRule),
        FactorRoots,
        CollectRoots,
        NormalizeRational,
        QuotientRule,
        PolynomialDerivative,
        SimplifyDerivative,
        ComparisonResidual,
        CriticalPoint,
        OpenCell,
        Endpoint,
        IntervalUnion,
    }

    impl TeachingRule {
        pub const fn stable_id(self) -> &'static str {
            match self {
                Self::EquationResidual => "equation.subtract_sides",
                Self::LinearIsolation => "equation.linear_isolation",
                Self::CompleteSquare => "equation.complete_square",
                Self::RepeatedPoleDecomposition => "calculus.repeated_pole_decomposition",
                Self::RepeatedPolePrimitive => "calculus.repeated_pole_primitive",
                Self::PowerSubstitution => "polynomial.power_substitution",
                Self::OuterRoots => "polynomial.outer_roots",
                Self::Lift => "polynomial.power_lift",
                Self::Factorization(rule) => rule.stable_id(),
                Self::FactorRoots => "polynomial.factor_roots",
                Self::CollectRoots => "polynomial.collect_domain_roots",
                Self::NormalizeRational => "calculus.normalize_rational",
                Self::QuotientRule => "calculus.rational_quotient_rule",
                Self::PolynomialDerivative => "calculus.normalized_polynomial_derivative",
                Self::SimplifyDerivative => "calculus.rational_derivative_reduction",
                Self::ComparisonResidual => "inequality.comparison_residual",
                Self::CriticalPoint => "inequality.critical_point",
                Self::OpenCell => "inequality.open_cell_sign",
                Self::Endpoint => "inequality.endpoint_admission",
                Self::IntervalUnion => "inequality.interval_union",
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TeachingEvidenceIndex {
        EquationResidual,
        EquationTransform,
        RepeatedPoleDecomposition,
        RepeatedPolePrimitive,
        Pattern,
        OuterRoots,
        Lift(usize),
        Factorization,
        FactorRoots(usize),
        SolutionSet,
        RationalNormalization,
        Derivative(usize),
        InequalityResidual,
        CriticalPoint(usize),
        OpenCell(usize),
        Endpoint(usize),
        IntervalUnion,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum TeachingClaim {
        EquationResidual(RationalPolynomial),
        LinearIsolation {
            coefficient: Rational,
            constant: Rational,
            root: Rational,
        },
        CompleteSquare {
            leading_coefficient: Rational,
            shift: Rational,
            squared_value: Rational,
        },
        RepeatedPoleDecomposition {
            numerator: RationalPolynomial,
            denominator: RationalPolynomial,
            polynomial_part: RationalPolynomial,
            pole: Rational,
            log_residue: Rational,
            double_residue: Rational,
        },
        RepeatedPolePrimitive(DomainExpression),
        /// P(x) = Q(x^power); solve Q(t) = 0 with t = x^power.
        PowerSubstitution {
            original: RationalPolynomial,
            power: usize,
            reduced: RationalPolynomial,
        },
        Roots(Box<AlgebraicRootResult>),
        Lift {
            power: usize,
            lift: Box<PolynomialLift>,
        },
        Factorization {
            original: RationalPolynomial,
            unit: Rational,
            factors: Vec<RationalPolynomial>,
        },
        PolynomialSolution(CertifiedSolutionSet),
        /// Exact normalized source, including historical nonzero restrictions.
        RationalNormalization(Box<RationalFunction>),
        RationalCalculus(Box<RationalCalculusCertificate>),
        ComparisonResidual(Box<RationalFunction>),
        CriticalPoint(InequalityCriticalPoint),
        OpenCell {
            lower: RealBound,
            upper: RealBound,
            sign: i8,
            included: bool,
        },
        Endpoint {
            root: ExactQuadraticRoot,
            sign: Option<i8>,
            included: bool,
        },
        IntervalUnion(Vec<RealInterval>),
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct TeachingRecord {
        pub index: usize,
        pub rule: TeachingRule,
        /// The preceding record denotes the accumulated checked prefix.
        pub premises: Vec<usize>,
        pub evidence: TeachingEvidenceIndex,
        /// Interpreted against the trace's original source and domain.
        pub claim: TeachingClaim,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct TeachingTrace {
        pub source: TeachingSource,
        pub coverage: TeachingCoverage,
        pub records: Vec<TeachingRecord>,
    }

    #[derive(Clone, Copy, Debug)]
    pub enum TeachingEvidence<'a> {
        SourcePolynomial {
            left: &'a DomainExpression,
            right: &'a DomainExpression,
            variable: &'a Symbol,
            domain: ScalarDomain,
            result: &'a crate::SolutionSetCertificate,
        },
        RepeatedPoleIntegral {
            source: &'a DomainExpression,
            variable: &'a Symbol,
            result: &'a crate::RepeatedPolePrimitive,
        },
        Polynomial {
            left: &'a DomainExpression,
            right: &'a DomainExpression,
            variable: &'a Symbol,
            domain: ScalarDomain,
            result: &'a SchoolPolynomialResult,
        },
        RationalDerivative {
            source: &'a DomainExpression,
            variable: &'a Symbol,
            result: &'a [RationalCalculusCertificate; 2],
        },
        Inequality {
            left: &'a DomainExpression,
            right: &'a DomainExpression,
            variable: &'a Symbol,
            comparison: ComparisonOperator,
            result: &'a InequalityResult,
        },
    }

    fn admit(
        source: &DomainExpression,
        domain: ScalarDomain,
        budget: &mut Budget,
    ) -> RecordResult<()> {
        if source.construction_domain() != Some(domain) || source.has_external_history() {
            return Err(StepRecordError::UnsupportedDomain);
        }
        if source.conditions().len() > super::MAX_CONDITIONS {
            return Err(StepRecordError::ResourceLimit);
        }
        budget.expression(source.expression())?;
        for condition in source.conditions() {
            budget.expression(condition.expression())?;
        }
        Ok(())
    }

    fn calculus_error(error: RationalCalculusError) -> StepRecordError {
        match error {
            RationalCalculusError::Evaluation(error) => error.into(),
            RationalCalculusError::DomainMismatch => StepRecordError::UnsupportedDomain,
            RationalCalculusError::NameLimit => StepRecordError::ResourceLimit,
            _ => StepRecordError::InvalidEvidence,
        }
    }

    fn polynomial_error(error: PolynomialEquationError) -> StepRecordError {
        match error {
            PolynomialEquationError::Evaluation(error) => error.into(),
            PolynomialEquationError::UnsupportedDomain => StepRecordError::UnsupportedDomain,
            _ => StepRecordError::InvalidEvidence,
        }
    }

    fn inequality_error(error: InequalityError) -> StepRecordError {
        match error {
            InequalityError::Evaluation(error)
            | InequalityError::Conversion(crate::RationalExpressionError::Evaluation(error)) => {
                error.into()
            }
            InequalityError::UnsupportedDegree => StepRecordError::UnsupportedDomain,
            _ => StepRecordError::InvalidEvidence,
        }
    }

    fn charge_function(value: &RationalFunction, budget: &mut Budget) -> RecordResult<()> {
        budget.polynomial(value.numerator())?;
        budget.polynomial(value.denominator())?;
        if value.excluded_zero_sets().len() > super::MAX_CONDITIONS {
            return Err(StepRecordError::ResourceLimit);
        }
        for polynomial in value.excluded_zero_sets() {
            budget.polynomial(polynomial)?;
        }
        Ok(())
    }

    fn charge_scalar(value: &Rational, budget: &mut Budget) -> RecordResult<()> {
        budget.context.check_rational(value)?;
        budget.consume(1)
    }

    fn charge_root(root: &ExactQuadraticRoot, budget: &mut Budget) -> RecordResult<()> {
        budget.consume(1)?;
        match root {
            ExactQuadraticRoot::Rational(value) => charge_scalar(value, budget),
            ExactQuadraticRoot::Algebraic {
                minimal_polynomial, ..
            } => budget.polynomial(minimal_polynomial),
        }
    }

    fn charge_roots(roots: &[PolynomialRootMultiplicity], budget: &mut Budget) -> RecordResult<()> {
        for root in roots {
            budget.consume(1)?;
            charge_root(root.root(), budget)?;
        }
        Ok(())
    }

    fn charge_root_proof(proof: &AlgebraicRootResult, budget: &mut Budget) -> RecordResult<()> {
        budget.polynomial(proof.original())?;
        if let AlgebraicRootSet::Finite(roots) = proof.roots() {
            for root in roots {
                charge_root(root, budget)?;
            }
        }
        for item in proof.evidence() {
            budget.consume(1)?;
            match item {
                AlgebraicRootEvidence::MonicNormalization(poly) => budget.polynomial(poly)?,
                AlgebraicRootEvidence::Discriminant(value) => charge_scalar(value, budget)?,
                AlgebraicRootEvidence::Classification(_) => {}
            }
        }
        Ok(())
    }

    fn charge_lift(lift: &PolynomialLift, budget: &mut Budget) -> RecordResult<()> {
        budget.polynomial(&lift.factor)?;
        budget.consume(1)?;
        match &lift.evidence {
            PolynomialLiftEvidence::Excluded(_) => Ok(()),
            PolynomialLiftEvidence::Quadratic(proof) => charge_root_proof(proof, budget),
            PolynomialLiftEvidence::FactorSearch(search) => {
                budget.polynomial(search.original())?;
                if let PolynomialZeroSet::Finite {
                    roots,
                    unresolved_cofactor,
                    ..
                } = search.zero_set()
                {
                    charge_roots(roots, budget)?;
                    if let Some(cofactor) = unresolved_cofactor {
                        budget.polynomial(cofactor)?;
                    }
                }
                if let Some(factorization) = search.factorization() {
                    charge_scalar(factorization.unit(), budget)?;
                    for factor in factorization
                        .factors()
                        .iter()
                        .chain(factorization.unresolved())
                    {
                        budget.consume(1)?;
                        budget.polynomial(factor.polynomial())?;
                    }
                }
                for item in search.root_evidence() {
                    budget.consume(1)?;
                    budget.polynomial(item.factor())?;
                    charge_root_proof(item.roots(), budget)?;
                }
                Ok(())
            }
        }
    }

    fn charge_solution(solution: &CertifiedSolutionSet, budget: &mut Budget) -> RecordResult<()> {
        match solution {
            CertifiedSolutionSet::Finite(roots) => charge_roots(roots, budget),
            CertifiedSolutionSet::Partial {
                roots,
                unresolved_cofactor,
            } => {
                charge_roots(roots, budget)?;
                budget.polynomial(unresolved_cofactor)
            }
            CertifiedSolutionSet::None | CertifiedSolutionSet::AllAdmissible => Ok(()),
        }
    }

    fn charge_bound(bound: &RealBound, budget: &mut Budget) -> RecordResult<()> {
        budget.consume(1)?;
        if let RealBound::Finite(root) = bound {
            charge_root(root, budget)?;
        }
        Ok(())
    }

    fn push(
        records: &mut Vec<TeachingRecord>,
        rule: TeachingRule,
        evidence: TeachingEvidenceIndex,
        claim: TeachingClaim,
        budget: &mut Budget,
    ) -> RecordResult<()> {
        let index = records.len();
        budget.check_steps(index + 1)?;
        budget.consume(1)?;
        records.push(TeachingRecord {
            index,
            rule,
            premises: previous(index),
            evidence,
            claim,
        });
        Ok(())
    }

    fn accepts(comparison: ComparisonOperator, sign: i8) -> bool {
        match comparison {
            ComparisonOperator::Less => sign < 0,
            ComparisonOperator::LessOrEqual => sign <= 0,
            ComparisonOperator::Greater => sign > 0,
            ComparisonOperator::GreaterOrEqual => sign >= 0,
        }
    }

    /// Verify the native evidence, then project its checked mathematical
    /// statements. Unsupported or partial evidence is never upgraded.
    pub fn record_teaching_steps(
        evidence: TeachingEvidence<'_>,
        limits: StepLimits,
    ) -> Result<TeachingTrace, StepRecordError> {
        use TeachingClaim as Claim;
        use TeachingEvidenceIndex as Evidence;
        use TeachingRule as Rule;

        let mut budget = Budget::new(limits);
        let mut records = Vec::new();
        let mut coverage = TeachingCoverage::CompleteTrace;
        let source = match evidence {
            TeachingEvidence::SourcePolynomial {
                left,
                right,
                variable,
                domain,
                result,
            } => {
                check_name(variable)?;
                admit(left, domain, &mut budget)?;
                admit(right, domain, &mut budget)?;
                if domain == ScalarDomain::Integer
                    || !left.conditions().is_empty()
                    || !right.conditions().is_empty()
                {
                    return Err(StepRecordError::UnsupportedDomain);
                }
                let lhs = budget.work.convert(left.expression(), variable)?;
                let rhs = budget.work.convert(right.expression(), variable)?;
                let residual = budget.work.subtract(&lhs, &rhs)?;
                budget.polynomial(&residual)?;
                if !matches!(residual.degree(), Some(1 | 2)) {
                    return Err(StepRecordError::UnsupportedDomain);
                }
                if !matches!(
                    result.solutions,
                    CertifiedSolutionSet::None | CertifiedSolutionSet::Finite(_)
                ) || !crate::verify_solution_set(
                    &budget.context,
                    left,
                    right,
                    variable,
                    domain,
                    result,
                )
                .map_err(|error| match error {
                    crate::SolutionCertificateError::Evaluation(error) => error.into(),
                    _ => StepRecordError::InvalidEvidence,
                })? {
                    return Err(StepRecordError::InvalidEvidence);
                }
                push(
                    &mut records,
                    Rule::EquationResidual,
                    Evidence::EquationResidual,
                    Claim::EquationResidual(residual.clone()),
                    &mut budget,
                )?;
                let (rule, claim) = match residual.coefficients() {
                    [b, a] => {
                        let minus_b = budget
                            .work
                            .subtract_scalar(&Rational::from(Integer::from(0)), b)?;
                        let root = budget.work.quotient(&minus_b, a)?;
                        charge_scalar(&root, &mut budget)?;
                        (
                            Rule::LinearIsolation,
                            Claim::LinearIsolation {
                                coefficient: a.clone(),
                                constant: b.clone(),
                                root,
                            },
                        )
                    }
                    [c, b, a] => {
                        let two = Rational::from(Integer::from(2));
                        let twice_a = budget.work.multiply_scalar(&two, a)?;
                        let shift = budget.work.quotient(b, &twice_a)?;
                        let shift_squared = budget.work.multiply_scalar(&shift, &shift)?;
                        let constant = budget.work.quotient(c, a)?;
                        let squared_value =
                            budget.work.subtract_scalar(&shift_squared, &constant)?;
                        charge_scalar(&shift, &mut budget)?;
                        charge_scalar(&squared_value, &mut budget)?;
                        (
                            Rule::CompleteSquare,
                            Claim::CompleteSquare {
                                leading_coefficient: a.clone(),
                                shift,
                                squared_value,
                            },
                        )
                    }
                    _ => return Err(StepRecordError::UnsupportedDomain),
                };
                push(
                    &mut records,
                    rule,
                    Evidence::EquationTransform,
                    claim,
                    &mut budget,
                )?;
                charge_solution(&result.solutions, &mut budget)?;
                push(
                    &mut records,
                    Rule::CollectRoots,
                    Evidence::SolutionSet,
                    Claim::PolynomialSolution(result.solutions.clone()),
                    &mut budget,
                )?;
                TeachingSource::Polynomial {
                    left: left.clone(),
                    right: right.clone(),
                    variable: variable.clone(),
                    domain,
                }
            }
            TeachingEvidence::RepeatedPoleIntegral {
                source,
                variable,
                result,
            } => {
                check_name(variable)?;
                admit(source, ScalarDomain::Real, &mut budget)?;
                budget
                    .context
                    .verify_real_repeated_pole_primitive(source, variable, result)
                    .map_err(|error| match error {
                        crate::ElementaryIntegrationError::Evaluation(error) => error.into(),
                        _ => StepRecordError::InvalidEvidence,
                    })?;
                for polynomial in [
                    result.numerator(),
                    result.denominator(),
                    result.polynomial_part(),
                ] {
                    budget.polynomial(polynomial)?;
                }
                for scalar in [result.pole(), result.log_residue(), result.double_residue()] {
                    charge_scalar(scalar, &mut budget)?;
                }
                push(
                    &mut records,
                    Rule::RepeatedPoleDecomposition,
                    Evidence::RepeatedPoleDecomposition,
                    Claim::RepeatedPoleDecomposition {
                        numerator: result.numerator().clone(),
                        denominator: result.denominator().clone(),
                        polynomial_part: result.polynomial_part().clone(),
                        pole: result.pole().clone(),
                        log_residue: result.log_residue().clone(),
                        double_residue: result.double_residue().clone(),
                    },
                    &mut budget,
                )?;
                admit(result.primitive(), ScalarDomain::Real, &mut budget)?;
                push(
                    &mut records,
                    Rule::RepeatedPolePrimitive,
                    Evidence::RepeatedPolePrimitive,
                    Claim::RepeatedPolePrimitive(result.primitive().clone()),
                    &mut budget,
                )?;
                TeachingSource::RepeatedPoleIntegral {
                    source: source.clone(),
                    variable: variable.clone(),
                }
            }
            TeachingEvidence::Polynomial {
                left,
                right,
                variable,
                domain,
                result,
            } => {
                check_name(variable)?;
                admit(left, domain, &mut budget)?;
                admit(right, domain, &mut budget)?;
                if !budget
                    .context
                    .verify_school_polynomial_equation(left, right, variable, domain, result)
                    .map_err(polynomial_error)?
                {
                    return Err(StepRecordError::InvalidEvidence);
                }
                match result {
                    SchoolPolynomialResult::Substitution(pattern) => {
                        budget.polynomial(&pattern.original)?;
                        budget.polynomial(pattern.outer.original())?;
                        push(
                            &mut records,
                            Rule::PowerSubstitution,
                            Evidence::Pattern,
                            Claim::PowerSubstitution {
                                original: pattern.original.clone(),
                                power: pattern.power,
                                reduced: pattern.outer.original().clone(),
                            },
                            &mut budget,
                        )?;
                        charge_root_proof(&pattern.outer, &mut budget)?;
                        push(
                            &mut records,
                            Rule::OuterRoots,
                            Evidence::OuterRoots,
                            Claim::Roots(Box::new(pattern.outer.clone())),
                            &mut budget,
                        )?;
                        for (index, lift) in pattern.lifts.iter().enumerate() {
                            charge_lift(lift, &mut budget)?;
                            if matches!(&lift.evidence, PolynomialLiftEvidence::FactorSearch(_)) {
                                coverage = TeachingCoverage::PartialTrace;
                            }
                            push(
                                &mut records,
                                Rule::Lift,
                                Evidence::Lift(index),
                                Claim::Lift {
                                    power: pattern.power,
                                    lift: Box::new(lift.clone()),
                                },
                                &mut budget,
                            )?;
                        }
                    }
                    SchoolPolynomialResult::Factored(factored) => {
                        budget.polynomial(&factored.original)?;
                        charge_scalar(&factored.unit, &mut budget)?;
                        for factor in &factored.factors {
                            budget.polynomial(factor)?;
                        }
                        push(
                            &mut records,
                            Rule::Factorization(factored.rule),
                            Evidence::Factorization,
                            Claim::Factorization {
                                original: factored.original.clone(),
                                unit: factored.unit.clone(),
                                factors: factored.factors.clone(),
                            },
                            &mut budget,
                        )?;
                        for (index, proof) in factored.certificate.factors.iter().enumerate() {
                            charge_root_proof(proof, &mut budget)?;
                            push(
                                &mut records,
                                Rule::FactorRoots,
                                Evidence::FactorRoots(index),
                                Claim::Roots(Box::new(proof.clone())),
                                &mut budget,
                            )?;
                        }
                    }
                }
                if matches!(result.solutions(), CertifiedSolutionSet::Partial { .. }) {
                    coverage = TeachingCoverage::PartialTrace;
                }
                charge_solution(result.solutions(), &mut budget)?;
                push(
                    &mut records,
                    Rule::CollectRoots,
                    Evidence::SolutionSet,
                    Claim::PolynomialSolution(result.solutions().clone()),
                    &mut budget,
                )?;
                TeachingSource::Polynomial {
                    left: left.clone(),
                    right: right.clone(),
                    variable: variable.clone(),
                    domain,
                }
            }
            TeachingEvidence::RationalDerivative {
                source,
                variable,
                result,
            } => {
                check_name(variable)?;
                admit(source, ScalarDomain::Real, &mut budget)?;
                budget
                    .context
                    .verify_rational_domain_derivative(source, variable, result)
                    .map_err(calculus_error)?;
                let normalization = certify_rational_calculus(
                    &budget.context,
                    source,
                    source,
                    variable,
                    RationalCalculusRelation::Identity,
                )
                .map_err(calculus_error)?;
                verify_rational_calculus(
                    &budget.context,
                    source,
                    source,
                    variable,
                    RationalCalculusRelation::Identity,
                    &normalization,
                )
                .map_err(calculus_error)?;
                charge_function(&normalization.value, &mut budget)?;
                let rule = if normalization.value.denominator().degree() == Some(0) {
                    Rule::PolynomialDerivative
                } else {
                    Rule::QuotientRule
                };
                push(
                    &mut records,
                    Rule::NormalizeRational,
                    Evidence::RationalNormalization,
                    Claim::RationalNormalization(Box::new(normalization.value)),
                    &mut budget,
                )?;
                for (index, certificate) in result.iter().enumerate() {
                    admit(&certificate.source, ScalarDomain::Real, &mut budget)?;
                    admit(&certificate.candidate, ScalarDomain::Real, &mut budget)?;
                    charge_function(&certificate.value, &mut budget)?;
                    push(
                        &mut records,
                        if index == 0 {
                            rule
                        } else {
                            Rule::SimplifyDerivative
                        },
                        Evidence::Derivative(index),
                        Claim::RationalCalculus(Box::new(certificate.clone())),
                        &mut budget,
                    )?;
                }
                TeachingSource::RationalDerivative {
                    source: source.clone(),
                    variable: variable.clone(),
                }
            }
            TeachingEvidence::Inequality {
                left,
                right,
                variable,
                comparison,
                result,
            } => {
                check_name(variable)?;
                admit(left, ScalarDomain::Real, &mut budget)?;
                admit(right, ScalarDomain::Real, &mut budget)?;
                if !budget
                    .context
                    .verify_expression_inequality(left, right, variable, comparison, result)
                    .map_err(inequality_error)?
                {
                    return Err(StepRecordError::InvalidEvidence);
                }
                charge_function(result.function(), &mut budget)?;
                push(
                    &mut records,
                    Rule::ComparisonResidual,
                    Evidence::InequalityResidual,
                    Claim::ComparisonResidual(Box::new(result.function().clone())),
                    &mut budget,
                )?;
                let points = result.critical_points();
                for (index, point) in points.iter().enumerate() {
                    charge_root(point.root(), &mut budget)?;
                    push(
                        &mut records,
                        Rule::CriticalPoint,
                        Evidence::CriticalPoint(index),
                        Claim::CriticalPoint(point.clone()),
                        &mut budget,
                    )?;
                }
                for (index, &sign) in result.segment_signs().iter().enumerate() {
                    let lower = index
                        .checked_sub(1)
                        .map_or(RealBound::NegativeInfinity, |i| {
                            RealBound::Finite(points[i].root().clone())
                        });
                    let upper = points.get(index).map_or(RealBound::PositiveInfinity, |p| {
                        RealBound::Finite(p.root().clone())
                    });
                    charge_bound(&lower, &mut budget)?;
                    charge_bound(&upper, &mut budget)?;
                    push(
                        &mut records,
                        Rule::OpenCell,
                        Evidence::OpenCell(index),
                        Claim::OpenCell {
                            lower,
                            upper,
                            sign,
                            included: accepts(comparison, sign),
                        },
                        &mut budget,
                    )?;
                    if let Some(point) = points.get(index) {
                        charge_root(point.root(), &mut budget)?;
                        let point_sign = if point.is_excluded() {
                            None
                        } else if point.numerator_multiplicity() > 0 {
                            Some(0)
                        } else {
                            Some(sign)
                        };
                        push(
                            &mut records,
                            Rule::Endpoint,
                            Evidence::Endpoint(index),
                            Claim::Endpoint {
                                root: point.root().clone(),
                                sign: point_sign,
                                included: point_sign.is_some_and(|s| accepts(comparison, s)),
                            },
                            &mut budget,
                        )?;
                    }
                }
                for interval in result.intervals() {
                    budget.consume(1)?;
                    charge_bound(&interval.lower, &mut budget)?;
                    charge_bound(&interval.upper, &mut budget)?;
                }
                push(
                    &mut records,
                    Rule::IntervalUnion,
                    Evidence::IntervalUnion,
                    Claim::IntervalUnion(result.intervals().to_vec()),
                    &mut budget,
                )?;
                TeachingSource::Inequality {
                    left: left.clone(),
                    right: right.clone(),
                    variable: variable.clone(),
                    comparison,
                }
            }
        };
        Ok(TeachingTrace {
            source,
            coverage,
            records,
        })
    }

    /// Recheck the independently supplied source and native evidence, then
    /// reject changes to any claim, order, premise, rule or completeness label.
    pub fn verify_teaching_steps(
        evidence: TeachingEvidence<'_>,
        claimed: &TeachingTrace,
        limits: StepLimits,
    ) -> Result<(), StepRecordError> {
        if claimed.records.len() > limits.max_steps.min(super::MAX_STEPS) {
            return Err(StepRecordError::ResourceLimit);
        }
        let expected = record_teaching_steps(evidence, limits)?;
        if &expected != claimed {
            return Err(StepRecordError::InvalidRecord);
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::EvaluationContext;
        use mathema::{Expr, Integer};

        fn p(values: &[i64]) -> RationalPolynomial {
            RationalPolynomial::new(
                values
                    .iter()
                    .map(|&v| Rational::from(Integer::from(v)))
                    .collect(),
            )
        }

        fn source(expression: Expr) -> DomainExpression {
            DomainExpression::from_expr_in_domain(expression, ScalarDomain::Real, 2048, 32).unwrap()
        }

        fn polynomial(values: &[i64], variable: &Symbol) -> DomainExpression {
            source(p(values).to_expr(variable))
        }

        #[test]
        fn power_lifts_and_exclusions_are_checked() {
            let context = EvaluationContext::default();
            let x = Symbol::new("x").unwrap();
            let left = polynomial(&[-16, 0, 0, 0, 1], &x);
            let right = source(0.into());
            let result = context
                .solve_school_polynomial_equation(&left, &right, &x, ScalarDomain::Real)
                .unwrap()
                .unwrap();
            let evidence = TeachingEvidence::Polynomial {
                left: &left,
                right: &right,
                variable: &x,
                domain: ScalarDomain::Real,
                result: &result,
            };
            let limits = StepLimits::default();
            let trace = record_teaching_steps(evidence, limits).unwrap();
            assert_eq!(trace.coverage, TeachingCoverage::CompleteTrace);
            assert!(trace.records.iter().any(|record| matches!(
                &record.claim, TeachingClaim::Lift { lift, .. }
                if matches!(lift.evidence, PolynomialLiftEvidence::Excluded(_))
            )));
            assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
            let mut missing = trace.clone();
            missing.records.remove(1);
            assert_eq!(
                verify_teaching_steps(evidence, &missing, limits),
                Err(StepRecordError::InvalidRecord)
            );
            let mut reordered = trace.clone();
            reordered.records.swap(1, 2);
            assert!(verify_teaching_steps(evidence, &reordered, limits).is_err());
            let wrong = polynomial(&[-15, 0, 0, 0, 1], &x);
            assert!(
                record_teaching_steps(
                    TeachingEvidence::Polynomial {
                        left: &wrong,
                        right: &right,
                        variable: &x,
                        domain: ScalarDomain::Real,
                        result: &result,
                    },
                    limits
                )
                .is_err()
            );
            assert!(
                record_teaching_steps(
                    evidence,
                    StepLimits {
                        max_steps: 1,
                        ..limits
                    }
                )
                .is_err()
            );
        }

        #[test]
        fn partial_lifts_cannot_claim_complete_teaching() {
            let context = EvaluationContext::default();
            let x = Symbol::new("x").unwrap();
            let left = polynomial(&[-2, 0, 0, 1], &x);
            let right = source(0.into());
            let result = context
                .solve_school_polynomial_equation(&left, &right, &x, ScalarDomain::Real)
                .unwrap()
                .unwrap();
            let evidence = TeachingEvidence::Polynomial {
                left: &left,
                right: &right,
                variable: &x,
                domain: ScalarDomain::Real,
                result: &result,
            };
            let limits = StepLimits::default();
            let mut trace = record_teaching_steps(evidence, limits).unwrap();
            assert_eq!(trace.coverage, TeachingCoverage::PartialTrace);
            trace.coverage = TeachingCoverage::CompleteTrace;
            assert!(verify_teaching_steps(evidence, &trace, limits).is_err());
        }

        #[test]
        fn quotient_rule_reduction_and_historical_hole() {
            let context = EvaluationContext::default();
            let x = Symbol::new("x").unwrap();
            let numerator = p(&[-1, 0, 1]).to_expr(&x);
            let denominator = p(&[-1, 1]).to_expr(&x);
            let input = source(Expr::mul([numerator, Expr::pow(denominator, (-1).into())]));
            let result = context
                .differentiate_rational_domain_expression(&input, &x)
                .unwrap();
            let evidence = TeachingEvidence::RationalDerivative {
                source: &input,
                variable: &x,
                result: &result,
            };
            let limits = StepLimits::default();
            let trace = record_teaching_steps(evidence, limits).unwrap();
            assert_eq!(trace.records.len(), 3);
            assert_eq!(trace.records[1].rule, TeachingRule::PolynomialDerivative);
            assert_eq!(trace.records[2].rule, TeachingRule::SimplifyDerivative);
            assert!(
                matches!(&trace.records[0].claim, TeachingClaim::RationalNormalization(f) if !f.excluded_zero_sets().is_empty())
            );
            assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
            let mut forged = trace.clone();
            forged.records[1].rule = TeachingRule::QuotientRule;
            assert!(verify_teaching_steps(evidence, &forged, limits).is_err());
            let mut wrong = result.clone();
            wrong.swap(0, 1);
            assert!(
                record_teaching_steps(
                    TeachingEvidence::RationalDerivative {
                        source: &input,
                        variable: &x,
                        result: &wrong,
                    },
                    limits
                )
                .is_err()
            );
            let reciprocal = source(Expr::pow(Expr::from(x.clone()), (-1).into()));
            let result = context
                .differentiate_rational_domain_expression(&reciprocal, &x)
                .unwrap();
            let trace = record_teaching_steps(
                TeachingEvidence::RationalDerivative {
                    source: &reciprocal,
                    variable: &x,
                    result: &result,
                },
                limits,
            )
            .unwrap();
            assert_eq!(trace.records[1].rule, TeachingRule::QuotientRule);
        }

        #[test]
        fn sign_chart_checks_every_cell_and_endpoint() {
            let context = EvaluationContext::default();
            let x = Symbol::new("x").unwrap();
            let left = polynomial(&[6, -5, -2, 1], &x);
            let right = source(0.into());
            let comparison = ComparisonOperator::GreaterOrEqual;
            let result = context
                .solve_factored_expression_inequality(&left, &right, &x, comparison)
                .unwrap();
            let evidence = TeachingEvidence::Inequality {
                left: &left,
                right: &right,
                variable: &x,
                comparison,
                result: &result,
            };
            let limits = StepLimits::default();
            let trace = record_teaching_steps(evidence, limits).unwrap();
            assert_eq!(trace.records.len(), 12);
            assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
            let signs: Vec<_> = trace
                .records
                .iter()
                .filter_map(|record| match &record.claim {
                    TeachingClaim::OpenCell { sign, .. } => Some(*sign),
                    _ => None,
                })
                .collect();
            assert_eq!(signs, vec![-1, 1, -1, 1]);
            let mut forged = trace.clone();
            let endpoint = forged
                .records
                .iter_mut()
                .find(|record| record.rule == TeachingRule::Endpoint)
                .unwrap();
            if let TeachingClaim::Endpoint { included, .. } = &mut endpoint.claim {
                *included = !*included;
            }
            assert!(verify_teaching_steps(evidence, &forged, limits).is_err());
            let wrong = TeachingEvidence::Inequality {
                left: &left,
                right: &right,
                variable: &x,
                comparison: ComparisonOperator::Greater,
                result: &result,
            };
            assert!(record_teaching_steps(wrong, limits).is_err());
        }

        #[test]
        fn direct_factorization_preserves_factors_and_domain_classification() {
            let context = EvaluationContext::default();
            let x = Symbol::new("x").unwrap();
            let left = polynomial(&[-5, 4, 5, 2, 1], &x);
            let right = source(0.into());
            let result = context
                .solve_school_polynomial_equation(&left, &right, &x, ScalarDomain::Real)
                .unwrap()
                .unwrap();
            let evidence = TeachingEvidence::Polynomial {
                left: &left,
                right: &right,
                variable: &x,
                domain: ScalarDomain::Real,
                result: &result,
            };
            let limits = StepLimits::default();
            let trace = record_teaching_steps(evidence, limits).unwrap();
            assert_eq!(trace.coverage, TeachingCoverage::CompleteTrace);
            assert_eq!(
                trace.records[0].rule,
                TeachingRule::Factorization(SchoolFactorRule::DifferenceOfSquares)
            );
            assert!(matches!(
                &trace.records[0].claim,
                TeachingClaim::Factorization { factors, .. }
                if factors == &vec![p(&[-1, 1, 1]), p(&[5, 1, 1])]
            ));
            assert!(matches!(
                &trace.records[3].claim,
                TeachingClaim::PolynomialSolution(CertifiedSolutionSet::Finite(roots))
                if roots.len() == 2 && roots.iter().all(|root|
                    root.root().minimal_polynomial() == Some(&p(&[-1, 1, 1])))
            ));
            assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
            let mut forged = trace.clone();
            forged.records[2].premises.clear();
            assert!(verify_teaching_steps(evidence, &forged, limits).is_err());
            assert_eq!(
                record_teaching_steps(
                    evidence,
                    StepLimits {
                        max_nodes: 1,
                        ..limits
                    }
                ),
                Err(StepRecordError::ResourceLimit)
            );
        }

        #[test]
        fn inequality_hole_remains_open_and_unbound_source_is_refused() {
            let context = EvaluationContext::default();
            let x = Symbol::new("x").unwrap();
            let left = polynomial(&[-1, 0, 1], &x)
                .divide(polynomial(&[-1, 1], &x), 32)
                .unwrap();
            let right = source(0.into());
            let comparison = ComparisonOperator::GreaterOrEqual;
            let result = context
                .solve_factored_expression_inequality(&left, &right, &x, comparison)
                .unwrap();
            let evidence = TeachingEvidence::Inequality {
                left: &left,
                right: &right,
                variable: &x,
                comparison,
                result: &result,
            };
            let limits = StepLimits::default();
            let trace = record_teaching_steps(evidence, limits).unwrap();
            assert!(trace.records.iter().any(|record| matches!(
                &record.claim,
                TeachingClaim::Endpoint { root, sign: None, included: false }
                if root.as_rational() == Some(&Rational::from(Integer::from(1)))
            )));
            assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
            let unbound = DomainExpression::from_expr(0.into(), 2048).unwrap();
            assert_eq!(
                record_teaching_steps(
                    TeachingEvidence::Inequality {
                        left: &left,
                        right: &unbound,
                        variable: &x,
                        comparison,
                        result: &result,
                    },
                    limits
                ),
                Err(StepRecordError::UnsupportedDomain)
            );
        }
    }
}
