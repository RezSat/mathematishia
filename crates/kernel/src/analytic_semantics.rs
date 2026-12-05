//! Checked preconditions for the existing real and complex scalar grammar.

use std::{cmp::Ordering, error::Error, fmt};

use mathema::{
    Condition, DefinednessError, DomainExpression, Expr, ExprView, Integer, Rational, ScalarDomain,
    definedness_obligations, definedness_obligations_in_domain,
};

use crate::{
    Assumptions, ConditionStatus, ExactQuadraticRoot, QuadraticBranch, RationalPolynomial,
};

const MAX_NODES: usize = 2_048;
const MAX_DEPTH: usize = 64;
const MAX_CONDITIONS: usize = 128;
const MAX_SCALAR_BITS: u64 = 4_096;
const MAX_NAME_BYTES: usize = 4_096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainPreconditionError {
    UnsupportedDomain,
    UnboundSource,
    Definedness(DefinednessError),
    DepthLimit,
    ScalarLimit,
    NameLimit,
}

impl fmt::Display for DomainPreconditionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedDomain => f.write_str("unsupported scalar domain"),
            Self::UnboundSource => f.write_str("source has unbound or externally supplied history"),
            Self::Definedness(error) => error.fmt(f),
            Self::DepthLimit => f.write_str("domain precondition depth limit exceeded"),
            Self::ScalarLimit => f.write_str("domain precondition scalar limit exceeded"),
            Self::NameLimit => f.write_str("domain precondition name limit exceeded"),
        }
    }
}

impl Error for DomainPreconditionError {}

impl From<DefinednessError> for DomainPreconditionError {
    fn from(error: DefinednessError) -> Self {
        Self::Definedness(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainPreconditionStatus {
    Proven,
    Conditional,
    Blocked,
    Refuted,
}

/// The assessment includes original restrictions, their nested obligations,
/// and explicit premises. It is not a certificate of expression equivalence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainPreconditionReport {
    status: DomainPreconditionStatus,
    construction_domain: Option<ScalarDomain>,
    external_history: bool,
    conditions: Vec<(Condition, ConditionStatus)>,
}

impl DomainPreconditionReport {
    pub fn status(&self) -> DomainPreconditionStatus {
        self.status
    }

    /// The domain declared during construction, not the caller's requested domain.
    pub fn construction_domain(&self) -> Option<ScalarDomain> {
        self.construction_domain
    }

    pub fn has_external_history(&self) -> bool {
        self.external_history
    }

    /// Requires a declared construction domain without externally supplied
    /// restrictions. This cannot recover history erased in a raw Expr before
    /// DomainExpression construction, or prove transformation equivalence.
    pub fn check_bound(
        source: &DomainExpression,
        domain: ScalarDomain,
        assumptions: &Assumptions,
    ) -> Result<Self, DomainPreconditionError> {
        source.check_construction_domain(domain)?;
        if source.construction_domain().is_none() || source.has_external_history() {
            return Err(DomainPreconditionError::UnboundSource);
        }
        check_domain_preconditions(source, domain, assumptions)
    }

    pub fn conditions(&self) -> &[(Condition, ConditionStatus)] {
        &self.conditions
    }
}

fn inspect(
    expression: &Expr,
    remaining: &mut usize,
    allow_real_abs: bool,
) -> Result<(), DomainPreconditionError> {
    let mut pending = vec![(expression, 0)];
    while let Some((node, depth)) = pending.pop() {
        *remaining = remaining
            .checked_sub(1)
            .ok_or(DefinednessError::NodeLimitExceeded)?;
        if depth > MAX_DEPTH {
            return Err(DomainPreconditionError::DepthLimit);
        }
        match node.view() {
            ExprView::Integer(n) if n.bit_len() > MAX_SCALAR_BITS => {
                return Err(DomainPreconditionError::ScalarLimit);
            }
            ExprView::Rational(q)
                if q.numerator().bit_len() > MAX_SCALAR_BITS
                    || q.denominator().bit_len() > MAX_SCALAR_BITS =>
            {
                return Err(DomainPreconditionError::ScalarLimit);
            }
            ExprView::Symbol(s) if s.name().len() > MAX_NAME_BYTES => {
                return Err(DomainPreconditionError::NameLimit);
            }
            ExprView::Function { name, argument } => {
                if name.name() == "abs" && !allow_real_abs {
                    return Err(DefinednessError::UnsupportedFunction.into());
                }
                if name.name().len() > MAX_NAME_BYTES {
                    return Err(DomainPreconditionError::NameLimit);
                }
                pending.push((argument, depth + 1));
            }
            ExprView::Pow { base, exponent } => {
                pending.push((exponent, depth + 1));
                pending.push((base, depth + 1));
            }
            ExprView::Add(children) | ExprView::Mul(children) => {
                if children.len() > remaining.saturating_sub(pending.len()) {
                    return Err(DefinednessError::NodeLimitExceeded.into());
                }
                pending.extend(children.iter().map(|child| (child, depth + 1)));
            }
            _ => {}
        }
        if pending.len() > *remaining {
            return Err(DefinednessError::NodeLimitExceeded.into());
        }
    }
    Ok(())
}

fn append(
    conditions: &mut Vec<Condition>,
    condition: Condition,
) -> Result<(), DomainPreconditionError> {
    if !conditions.contains(&condition) {
        if conditions.len() == MAX_CONDITIONS {
            return Err(DefinednessError::ConditionLimitExceeded.into());
        }
        conditions.push(condition);
    }
    Ok(())
}

fn collect(
    expression: &Expr,
    domain: Option<ScalarDomain>,
    conditions: &mut Vec<Condition>,
) -> Result<(), DomainPreconditionError> {
    let required = match domain {
        Some(domain) => definedness_obligations_in_domain(expression, MAX_NODES, domain),
        None => definedness_obligations(expression, MAX_NODES),
    }?;
    for condition in required {
        append(conditions, condition)?;
    }
    Ok(())
}

// Sign of exact literals, their integer powers and products, without expanding
// large powers. Zero to a nonpositive power has no sign.
fn exact_sign(expression: &Expr) -> Option<Ordering> {
    use Ordering::{Equal, Greater, Less};

    match expression.view() {
        ExprView::Integer(n) => Some(n.cmp(&Integer::zero())),
        ExprView::Rational(q) => Some(q.numerator().cmp(&Integer::zero())),
        ExprView::Pow { base, exponent } => {
            let ExprView::Integer(n) = exponent.view() else {
                return None;
            };
            match exact_sign(base)? {
                Equal if n <= &Integer::zero() => None,
                Equal => Some(Equal),
                Greater => Some(Greater),
                Less => {
                    if n.modulo_u32(2) == Some(0) {
                        Some(Greater)
                    } else {
                        Some(Less)
                    }
                }
            }
        }
        ExprView::Function { name, argument } if name.name() == "abs" => {
            exact_sign(argument).map(|sign| if sign == Equal { Equal } else { Greater })
        }
        ExprView::Mul(factors) => {
            let mut negative = false;
            for factor in factors {
                match exact_sign(factor)? {
                    Equal => return Some(Equal),
                    Less => negative = !negative,
                    Greater => {}
                }
            }
            Some(if negative { Less } else { Greater })
        }
        _ => None,
    }
}

fn assess(condition: &Condition, assumptions: &Assumptions) -> ConditionStatus {
    let exact = match condition {
        Condition::NonZero(expr) => exact_sign(expr).map(|sign| sign != Ordering::Equal),
        Condition::Positive(expr) => exact_sign(expr).map(|sign| sign == Ordering::Greater),
        _ => None,
    };
    if let Some(holds) = exact {
        return if holds {
            ConditionStatus::Proven
        } else {
            ConditionStatus::Refuted
        };
    }
    // Exact refutations take precedence over implications from premises.
    let independent = Assumptions::new().assess(condition);
    if independent == ConditionStatus::Refuted {
        independent
    } else {
        assumptions.assess(condition)
    }
}

/// Inspect a normalized source and all retained and explicit conditions in a
/// selected real or complex domain. Symbols range over that domain; this
/// checks definedness, not complex branch identities or arbitrary membership.
/// Bound sources must be checked in their original construction domain.
/// For legacy unbound sources the caller supplies the domain; admission does
/// not recover missing provenance and is not a domain conversion API.
/// Newly admitted real absolute values require bound, non-external history.
///
/// All input trees share a fixed node budget. Assumed conditions never become
/// unconditional facts. Unrecognized functions and noninteger powers refuse
/// admission even in erased construction history or unused premises.
///
/// Raw Expr normalization cannot recover history that was discarded before a
/// DomainExpression was constructed. Callers must retain the original source
/// and independently verify any proposed transformation.
pub fn check_domain_preconditions(
    source: &DomainExpression,
    domain: ScalarDomain,
    assumptions: &Assumptions,
) -> Result<DomainPreconditionReport, DomainPreconditionError> {
    if !matches!(domain, ScalarDomain::Real | ScalarDomain::Complex) {
        return Err(DomainPreconditionError::UnsupportedDomain);
    }
    source.check_construction_domain(domain)?;
    check_preconditions(source, Some(domain), assumptions)
}

/// The legacy rewrite API has no domain argument. Unbound sources must use
/// the domain-independent algebraic grammar, including historical conditions.
pub(crate) fn check_rewrite_preconditions(
    source: &DomainExpression,
    assumptions: &Assumptions,
) -> Result<DomainPreconditionReport, DefinednessError> {
    let domain = source
        .construction_domain()
        .filter(|domain| matches!(domain, ScalarDomain::Real | ScalarDomain::Complex));
    check_preconditions(source, domain, assumptions).map_err(|error| match error {
        DomainPreconditionError::Definedness(error) => error,
        _ => DefinednessError::NodeLimitExceeded,
    })
}

fn check_preconditions(
    source: &DomainExpression,
    domain: Option<ScalarDomain>,
    assumptions: &Assumptions,
) -> Result<DomainPreconditionReport, DomainPreconditionError> {
    if source
        .conditions()
        .len()
        .saturating_add(assumptions.premises().len())
        > MAX_CONDITIONS
    {
        return Err(DefinednessError::ConditionLimitExceeded.into());
    }
    let allow_real_abs =
        source.construction_domain() == Some(ScalarDomain::Real) && !source.has_external_history();
    let mut remaining = MAX_NODES;
    inspect(source.expression(), &mut remaining, allow_real_abs)?;
    let inputs = source.conditions().iter().chain(assumptions.premises());
    for condition in inputs.clone() {
        inspect(condition.expression(), &mut remaining, allow_real_abs)?;
    }

    let mut conditions = Vec::new();
    for condition in inputs {
        append(&mut conditions, condition.clone())?;
        collect(condition.expression(), domain, &mut conditions)?;
    }
    collect(source.expression(), domain, &mut conditions)?;

    let conditions: Vec<_> = conditions
        .into_iter()
        .map(|condition| {
            let status = assess(&condition, assumptions);
            (condition, status)
        })
        .collect();
    let has = |status| conditions.iter().any(|(_, actual)| *actual == status);
    let status = if has(ConditionStatus::Refuted) {
        DomainPreconditionStatus::Refuted
    } else if has(ConditionStatus::Unknown) {
        DomainPreconditionStatus::Blocked
    } else if has(ConditionStatus::Assumed) {
        DomainPreconditionStatus::Conditional
    } else {
        DomainPreconditionStatus::Proven
    };

    Ok(DomainPreconditionReport {
        status,
        construction_domain: source.construction_domain(),
        external_history: source.has_external_history(),
        conditions,
    })
}

/// A real principal square-root operation with its original radicand and
/// checked source restrictions. The result is only valid on that source domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrincipalSquareRootClaim {
    pub source: DomainExpression,
    pub preconditions: DomainPreconditionReport,
    pub value: PrincipalSquareRootValue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrincipalSquareRootValue {
    Exact(ExactQuadraticRoot),
    Symbolic(DomainExpression),
    Undefined,
    Unsupported,
}

impl PrincipalSquareRootClaim {
    pub fn exact_value(&self) -> Option<&ExactQuadraticRoot> {
        match &self.value {
            PrincipalSquareRootValue::Exact(value) => Some(value),
            _ => None,
        }
    }

    pub fn symbolic_value(&self) -> Option<&DomainExpression> {
        match &self.value {
            PrincipalSquareRootValue::Symbolic(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_undefined(&self) -> bool {
        self.value == PrincipalSquareRootValue::Undefined
    }

    pub fn is_unsupported(&self) -> bool {
        self.value == PrincipalSquareRootValue::Unsupported
    }
}

fn literal_rational(expression: &Expr) -> Option<Rational> {
    match expression.view() {
        ExprView::Integer(value) => Some(value.clone().into()),
        ExprView::Rational(value) => Some(value.clone()),
        _ => None,
    }
}

fn square_base(expression: &Expr) -> Option<&Expr> {
    match expression.view() {
        ExprView::Pow { base, exponent } if exponent == &Expr::from(2) => Some(base),
        _ => None,
    }
}

fn square_root_polynomial(radicand: &Rational) -> RationalPolynomial {
    RationalPolynomial::new(vec![
        -radicand,
        Integer::zero().into(),
        Integer::one().into(),
    ])
}

fn bounded_scalar(value: &Rational) -> bool {
    value.numerator().bit_len() <= MAX_SCALAR_BITS
        && value.denominator().bit_len() <= MAX_SCALAR_BITS
}

impl DomainPreconditionReport {
    /// Evaluate a real principal square root of an explicitly bound radicand.
    /// Admits rational literals and syntactic squares, i.e. a bounded subset
    /// of exponent 1/2. Other rational powers and variable powers are refused.
    /// A square rewrites to abs(base), never to base. Unknown source
    /// conditions remain prerequisites, not unconditional facts.
    pub fn principal_square_root(
        source: &DomainExpression,
        assumptions: &Assumptions,
    ) -> Result<PrincipalSquareRootClaim, DomainPreconditionError> {
        let preconditions = Self::check_bound(source, ScalarDomain::Real, assumptions)?;
        let value = if preconditions.status() == DomainPreconditionStatus::Refuted {
            PrincipalSquareRootValue::Undefined
        } else if let Some(radicand) = literal_rational(source.expression()) {
            if radicand.numerator() < &Integer::zero() {
                PrincipalSquareRootValue::Undefined
            } else if let Some(root) = radicand.exact_sqrt() {
                PrincipalSquareRootValue::Exact(ExactQuadraticRoot::Rational(root))
            } else {
                PrincipalSquareRootValue::Exact(ExactQuadraticRoot::Algebraic {
                    minimal_polynomial: square_root_polynomial(&radicand),
                    branch: QuadraticBranch::UpperReal,
                })
            }
        } else if let Some(base) = square_base(source.expression()) {
            PrincipalSquareRootValue::Symbolic(source.rebuild_with_expression(
                Expr::abs(base.clone()),
                MAX_NODES,
                MAX_CONDITIONS,
            )?)
        } else {
            PrincipalSquareRootValue::Unsupported
        };
        Ok(PrincipalSquareRootClaim {
            source: source.clone(),
            preconditions,
            value,
        })
    }

    /// Independently check the source, domain report, branch and local identity.
    /// Does not invoke the square-root generator.
    pub fn verify_principal_square_root(
        expected_source: &DomainExpression,
        assumptions: &Assumptions,
        claim: &PrincipalSquareRootClaim,
    ) -> Result<bool, DomainPreconditionError> {
        let report = Self::check_bound(expected_source, ScalarDomain::Real, assumptions)?;
        Self::check_bound(&claim.source, ScalarDomain::Real, assumptions)?;
        if claim.source != *expected_source || claim.preconditions != report {
            return Ok(false);
        }
        let literal = literal_rational(expected_source.expression());
        if report.status() == DomainPreconditionStatus::Refuted
            || literal
                .as_ref()
                .is_some_and(|value| value.numerator() < &Integer::zero())
        {
            return Ok(claim.is_undefined());
        }
        if let Some(radicand) = literal {
            return Ok(match &claim.value {
                PrincipalSquareRootValue::Exact(ExactQuadraticRoot::Rational(root)) => {
                    bounded_scalar(root)
                        && root.numerator() >= &Integer::zero()
                        && root * root == radicand
                }
                PrincipalSquareRootValue::Exact(ExactQuadraticRoot::Algebraic {
                    minimal_polynomial,
                    branch,
                }) => {
                    *branch == QuadraticBranch::UpperReal
                        && minimal_polynomial.coefficients().len() == 3
                        && minimal_polynomial.coefficients().iter().all(bounded_scalar)
                        && *minimal_polynomial == square_root_polynomial(&radicand)
                        && radicand.exact_sqrt().is_none()
                }
                _ => false,
            });
        }
        if let Some(base) = square_base(expected_source.expression()) {
            let Some(result) = claim.symbolic_value() else {
                return Ok(false);
            };
            Self::check_bound(result, ScalarDomain::Real, assumptions)?;
            return Ok(result.expression() == &Expr::abs(base.clone())
                && result.conditions() == expected_source.conditions());
        }
        Ok(claim.is_unsupported())
    }
}

#[cfg(test)]
mod principal_root_tests {
    use super::*;
    use mathema::Symbol;

    fn bound(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(
            expression,
            ScalarDomain::Real,
            MAX_NODES,
            MAX_CONDITIONS,
        )
        .unwrap()
    }

    fn claim(source: &DomainExpression) -> PrincipalSquareRootClaim {
        DomainPreconditionReport::principal_square_root(source, &Assumptions::new()).unwrap()
    }

    fn verify(source: &DomainExpression, claim: &PrincipalSquareRootClaim) -> bool {
        DomainPreconditionReport::verify_principal_square_root(source, &Assumptions::new(), claim)
            .unwrap()
    }

    #[test]
    fn literal_roots_are_exact_and_nonnegative() {
        let fraction = Rational::new(9.into(), 25.into()).unwrap();
        let fraction_root = Rational::new(3.into(), 5.into()).unwrap();
        for (radicand, expected) in [
            (16.into(), Rational::from(Integer::from(4))),
            (0.into(), Rational::from(Integer::zero())),
            (fraction.into(), fraction_root),
        ] {
            let source = bound(radicand);
            let result = claim(&source);
            assert_eq!(
                result.exact_value(),
                Some(&ExactQuadraticRoot::Rational(expected))
            );
            assert!(verify(&source, &result));
        }
    }

    #[test]
    fn irrational_root_has_checked_upper_branch() {
        let source = bound(2.into());
        let mut result = claim(&source);
        assert_eq!(
            result.exact_value().unwrap().branch(),
            Some(QuadraticBranch::UpperReal)
        );
        assert!(verify(&source, &result));
        result.value = PrincipalSquareRootValue::Exact(ExactQuadraticRoot::Algebraic {
            minimal_polynomial: square_root_polynomial(&Integer::from(2).into()),
            branch: QuadraticBranch::LowerReal,
        });
        assert!(!verify(&source, &result));
    }

    #[test]
    fn negative_radicand_and_general_symbol_are_distinct() {
        let negative = bound((-1).into());
        let result = claim(&negative);
        assert!(result.is_undefined());
        assert!(verify(&negative, &result));
        let x = bound(Symbol::new("x").unwrap().into());
        assert!(claim(&x).is_unsupported());
    }

    #[test]
    fn square_rewrite_retains_erased_denominator_and_rejects_forgery() {
        let x = Expr::from(Symbol::new("x").unwrap());
        let erased = bound(0.into()).divide(bound(x.clone()), 16).unwrap();
        let sum = DomainExpression::add([erased, bound(x.clone())], 16).unwrap();
        let source = sum.pow_integer(2.into(), 16).unwrap();
        let mut result = claim(&source);
        let symbolic = result.symbolic_value().unwrap();
        assert_eq!(symbolic.expression(), &Expr::abs(x.clone()));
        assert_eq!(symbolic.conditions(), &[Condition::NonZero(x.clone())]);
        assert_eq!(
            result.preconditions.status(),
            DomainPreconditionStatus::Blocked
        );
        assert!(verify(&source, &result));
        result.value = PrincipalSquareRootValue::Symbolic(bound(Expr::abs(x.clone())));
        assert!(!verify(&source, &result));
        result.value = PrincipalSquareRootValue::Symbolic(bound(x));
        assert!(!verify(&source, &result));
    }

    #[test]
    fn root_admission_refuses_unbound_external_and_complex_sources() {
        let assumptions = Assumptions::new();
        let raw = DomainExpression::from_expr(16.into(), 16).unwrap();
        assert_eq!(
            DomainPreconditionReport::principal_square_root(&raw, &assumptions),
            Err(DomainPreconditionError::UnboundSource)
        );
        let external =
            DomainExpression::with_conditions(0.into(), [Condition::NonZero(2.into())], 16, 16)
                .unwrap();
        let source = DomainExpression::add([external, bound(16.into())], 16).unwrap();
        assert_eq!(
            DomainPreconditionReport::principal_square_root(&source, &assumptions),
            Err(DomainPreconditionError::UnboundSource)
        );
        let complex =
            DomainExpression::from_expr_in_domain(16.into(), ScalarDomain::Complex, 16, 16)
                .unwrap();
        assert!(DomainPreconditionReport::principal_square_root(&complex, &assumptions).is_err());
    }

    #[test]
    fn log_absolute_value_requires_nonzero_not_positive_argument() {
        for (argument, status) in [
            (-2, DomainPreconditionStatus::Proven),
            (0, DomainPreconditionStatus::Refuted),
            (2, DomainPreconditionStatus::Proven),
        ] {
            let source = bound(Expr::log(Expr::abs(argument.into())));
            assert_eq!(source.conditions(), &[Condition::NonZero(argument.into())]);
            let report = DomainPreconditionReport::check_bound(
                &source,
                ScalarDomain::Real,
                &Assumptions::new(),
            )
            .unwrap();
            assert_eq!(report.status(), status);
        }
        assert!(
            DomainExpression::from_expr_in_domain(
                Expr::abs(2.into()),
                ScalarDomain::Complex,
                16,
                16,
            )
            .is_err()
        );
    }

    #[test]
    fn absolute_zero_cannot_be_admitted_as_a_nonzero_denominator() {
        let source = bound(Expr::pow(Expr::abs(0.into()), (-1).into()));
        let premise = Condition::NonZero(Expr::abs(0.into()));
        let assumptions = Assumptions::from_conditions([premise]).unwrap();
        let report =
            DomainPreconditionReport::check_bound(&source, ScalarDomain::Real, &assumptions)
                .unwrap();
        assert_eq!(report.status(), DomainPreconditionStatus::Refuted);
    }

    #[test]
    fn zero_power_and_resource_limits_remain_explicit() {
        let source = bound(Expr::pow(0.into(), 0.into()));
        assert!(claim(&source).is_undefined());
        let two = Integer::from(2);
        let mut value = two.clone();
        for _ in 0..MAX_SCALAR_BITS {
            value = &value * &two;
        }
        let source = bound(value.into());
        assert_eq!(
            DomainPreconditionReport::principal_square_root(&source, &Assumptions::new()),
            Err(DomainPreconditionError::ScalarLimit)
        );
    }
}

/// An opt-in real analytic operation on separately bound source operands.
/// The integer-power expression grammar and existing rewrite APIs are unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealAnalyticOperation {
    Power {
        base: DomainExpression,
        exponent: DomainExpression,
    },
    LogAbs {
        argument: DomainExpression,
    },
}

/// For a reduced literal rational exponent, the odd branch is the real odd
/// root raised to the numerator; the even branch uses the principal root.
/// Nonliteral exponents use only exp(v * log(u)) on positive bases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RealAnalyticBranch {
    IntegerPower,
    PositiveBasePower,
    OddDenominatorPower,
    EvenDenominatorPower,
    LogAbs,
}

/// Nonnegativity is local to the operation contract, not an extension of the
/// legacy assumption or proof-graph grammar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealAnalyticRequirement {
    Condition(Condition),
    NonNegative(Expr),
}

/// A checked domain report, not a value, derivative or equivalence certificate.
/// Derivative requirements include the source requirements and are sufficient
/// for the local chain rule only when the operands are themselves differentiable.
/// Refuted means the selected real branch or its premises cannot be used;
/// in particular it does not rule out every interpretation of a variable power.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealAnalyticDomainClaim {
    pub source: RealAnalyticOperation,
    pub branch: RealAnalyticBranch,
    pub source_requirements: Vec<(RealAnalyticRequirement, ConditionStatus)>,
    pub derivative_requirements: Vec<(RealAnalyticRequirement, ConditionStatus)>,
}

impl RealAnalyticDomainClaim {
    pub fn source_status(&self) -> DomainPreconditionStatus {
        requirement_status(&self.source_requirements)
    }

    pub fn derivative_status(&self) -> DomainPreconditionStatus {
        requirement_status(&self.derivative_requirements)
    }
}

fn requirement_status(
    requirements: &[(RealAnalyticRequirement, ConditionStatus)],
) -> DomainPreconditionStatus {
    let has = |status| requirements.iter().any(|(_, actual)| *actual == status);
    if has(ConditionStatus::Refuted) {
        DomainPreconditionStatus::Refuted
    } else if has(ConditionStatus::Unknown) {
        DomainPreconditionStatus::Blocked
    } else if has(ConditionStatus::Assumed) {
        DomainPreconditionStatus::Conditional
    } else {
        DomainPreconditionStatus::Proven
    }
}

fn nonnegative_status(expression: &Expr, assumptions: &Assumptions) -> ConditionStatus {
    if let Some(sign) = exact_sign(expression) {
        return if sign == Ordering::Less {
            ConditionStatus::Refuted
        } else {
            ConditionStatus::Proven
        };
    }
    match expression.view() {
        ExprView::Function { name, .. } if name.name() == "abs" => {
            return ConditionStatus::Proven;
        }
        ExprView::Pow { exponent, .. } => {
            if let ExprView::Integer(n) = exponent.view()
                && n > &Integer::zero()
                && n.modulo_u32(2) == Some(0)
            {
                return ConditionStatus::Proven;
            }
        }
        _ => {}
    }
    match assess(&Condition::Positive(expression.clone()), assumptions) {
        ConditionStatus::Proven => ConditionStatus::Proven,
        ConditionStatus::Assumed => ConditionStatus::Assumed,
        _ => ConditionStatus::Unknown,
    }
}

type RealRequirements = Vec<(RealAnalyticRequirement, ConditionStatus)>;

fn add_real_requirement(
    requirements: &mut RealRequirements,
    requirement: RealAnalyticRequirement,
    assumptions: &Assumptions,
) -> Result<(), DomainPreconditionError> {
    if !requirements
        .iter()
        .any(|(existing, _)| existing == &requirement)
    {
        if requirements.len() >= MAX_CONDITIONS {
            return Err(DefinednessError::ConditionLimitExceeded.into());
        }
        let status = match &requirement {
            RealAnalyticRequirement::Condition(condition) => assess(condition, assumptions),
            RealAnalyticRequirement::NonNegative(expression) => {
                nonnegative_status(expression, assumptions)
            }
        };
        requirements.push((requirement, status));
    }
    Ok(())
}

fn operand_requirements(
    operands: &[&DomainExpression],
    assumptions: &Assumptions,
) -> Result<RealRequirements, DomainPreconditionError> {
    let mut remaining = MAX_NODES;
    let mut condition_count = assumptions.premises().len();
    for operand in operands {
        operand.check_construction_domain(ScalarDomain::Real)?;
        if operand.construction_domain().is_none() || operand.has_external_history() {
            return Err(DomainPreconditionError::UnboundSource);
        }
        condition_count = condition_count.saturating_add(operand.conditions().len());
        if condition_count > MAX_CONDITIONS {
            return Err(DefinednessError::ConditionLimitExceeded.into());
        }
        inspect(operand.expression(), &mut remaining, true)?;
        for condition in operand.conditions() {
            inspect(condition.expression(), &mut remaining, true)?;
        }
    }
    if condition_count > MAX_CONDITIONS {
        return Err(DefinednessError::ConditionLimitExceeded.into());
    }
    for premise in assumptions.premises() {
        inspect(premise.expression(), &mut remaining, true)?;
    }

    let mut requirements = Vec::new();
    for operand in operands {
        let report =
            DomainPreconditionReport::check_bound(operand, ScalarDomain::Real, assumptions)?;
        for (condition, _) in report.conditions() {
            add_real_requirement(
                &mut requirements,
                RealAnalyticRequirement::Condition(condition.clone()),
                assumptions,
            )?;
        }
    }
    Ok(requirements)
}

fn real_analytic_requirements(
    operation: &RealAnalyticOperation,
    assumptions: &Assumptions,
) -> Result<(RealAnalyticBranch, RealRequirements, RealRequirements), DomainPreconditionError> {
    use RealAnalyticBranch as Branch;
    use RealAnalyticRequirement as Requirement;

    let (branch, mut source, source_guard, derivative_guard) = match operation {
        RealAnalyticOperation::LogAbs { argument } => (
            Branch::LogAbs,
            operand_requirements(&[argument], assumptions)?,
            Some(Requirement::Condition(Condition::NonZero(
                argument.expression().clone(),
            ))),
            None,
        ),
        RealAnalyticOperation::Power { base, exponent } => {
            let source = operand_requirements(&[base, exponent], assumptions)?;
            let u = base.expression();
            let nonzero = || Requirement::Condition(Condition::NonZero(u.clone()));
            let positive = || Requirement::Condition(Condition::Positive(u.clone()));
            match exponent.expression().view() {
                ExprView::Integer(n) => (
                    Branch::IntegerPower,
                    source,
                    (n <= &Integer::zero()).then(nonzero),
                    None,
                ),
                ExprView::Rational(q) => {
                    let p = q.numerator();
                    let d = q.denominator();
                    let limit = Integer::from(32);
                    if p < &(-&limit) || p > &limit || d > &limit {
                        return Err(DefinednessError::UnsupportedExponent.into());
                    }
                    let negative = p < &Integer::zero();
                    if d.modulo_u32(2) == Some(0) {
                        (
                            Branch::EvenDenominatorPower,
                            source,
                            Some(if negative {
                                positive()
                            } else {
                                Requirement::NonNegative(u.clone())
                            }),
                            Some(positive()),
                        )
                    } else {
                        (
                            Branch::OddDenominatorPower,
                            source,
                            negative.then(nonzero),
                            Some(nonzero()),
                        )
                    }
                }
                _ => (Branch::PositiveBasePower, source, Some(positive()), None),
            }
        }
    };
    if let Some(guard) = source_guard {
        add_real_requirement(&mut source, guard, assumptions)?;
    }
    let mut derivative = source.clone();
    if let Some(guard) = derivative_guard {
        add_real_requirement(&mut derivative, guard, assumptions)?;
    }
    Ok((branch, source, derivative))
}

impl DomainPreconditionReport {
    /// Check the bounded real branch of a typed operation, preserving both
    /// operands' inherited restrictions and all explicit assumptions.
    /// Literal reduced noninteger exponents are limited to |p|, q <= 32.
    pub fn real_analytic_domain(
        operation: &RealAnalyticOperation,
        assumptions: &Assumptions,
    ) -> Result<RealAnalyticDomainClaim, DomainPreconditionError> {
        let (branch, source_requirements, derivative_requirements) =
            real_analytic_requirements(operation, assumptions)?;
        Ok(RealAnalyticDomainClaim {
            source: operation.clone(),
            branch,
            source_requirements,
            derivative_requirements,
        })
    }

    /// Reconstruct the required branch and guards from the expected operation,
    /// not the submitted report. No supplied status or source is trusted.
    pub fn verify_real_analytic_domain(
        operation: &RealAnalyticOperation,
        assumptions: &Assumptions,
        claim: &RealAnalyticDomainClaim,
    ) -> Result<bool, DomainPreconditionError> {
        let (branch, source, derivative) = real_analytic_requirements(operation, assumptions)?;
        Ok(claim.source == *operation
            && claim.branch == branch
            && claim.source_requirements == source
            && claim.derivative_requirements == derivative)
    }
}


const RADICAL_FACTOR_LIMIT: i64 = 1_000_000;

/// A positive square-free rational radicand and a nonnegative coefficient.
/// Zero is uniquely represented as 0 * sqrt(1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaledRadical {
    pub coefficient: Rational,
    pub radicand: Rational,
}

/// Separate bound operands retain restrictions even if arithmetic cancels
/// their values. This is not an extension of the nested expression grammar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RadicalOperation {
    Root(DomainExpression),
    Quotient {
        numerator: DomainExpression,
        denominator: DomainExpression,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RadicalSimplificationValue {
    Exact(ScaledRadical),
    Symbolic(DomainExpression),
    Undefined,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadicalSimplificationClaim {
    pub source: RadicalOperation,
    pub requirements: Vec<(RealAnalyticRequirement, ConditionStatus)>,
    pub value: RadicalSimplificationValue,
}

impl RadicalSimplificationClaim {
    pub fn status(&self) -> DomainPreconditionStatus {
        requirement_status(&self.requirements)
    }
}

fn radical_requirements(
    source: &RadicalOperation,
    assumptions: &Assumptions,
) -> Result<RealRequirements, DomainPreconditionError> {
    let (numerator, denominator) = match source {
        RadicalOperation::Root(value) => (value, None),
        RadicalOperation::Quotient {
            numerator,
            denominator,
        } => (numerator, Some(denominator)),
    };
    let mut operands = vec![numerator];
    operands.extend(denominator);
    let mut requirements = operand_requirements(&operands, assumptions)?;
    add_real_requirement(
        &mut requirements,
        RealAnalyticRequirement::NonNegative(numerator.expression().clone()),
        assumptions,
    )?;
    if let Some(denominator) = denominator {
        add_real_requirement(
            &mut requirements,
            RealAnalyticRequirement::Condition(Condition::Positive(
                denominator.expression().clone(),
            )),
            assumptions,
        )?;
    }
    Ok(requirements)
}

fn radical_literal(
    source: &RadicalOperation,
) -> Result<Option<Rational>, DomainPreconditionError> {
    let value = match source {
        RadicalOperation::Root(value) => literal_rational(value.expression()),
        RadicalOperation::Quotient {
            numerator,
            denominator,
        } => {
            let (Some(n), Some(d)) = (
                literal_rational(numerator.expression()),
                literal_rational(denominator.expression()),
            ) else {
                return Ok(None);
            };
            if n.numerator() < &Integer::zero() || d.numerator() <= &Integer::zero() {
                return Ok(None);
            }
            Rational::new(
                n.numerator() * d.denominator(),
                n.denominator() * d.numerator(),
            )
            .ok()
        }
    };
    if value.as_ref().is_some_and(|value| !bounded_scalar(value)) {
        return Err(DomainPreconditionError::ScalarLimit);
    }
    Ok(value)
}

fn small_positive(value: &Integer) -> Option<i64> {
    value
        .try_i64()
        .filter(|n| (1..=RADICAL_FACTOR_LIMIT).contains(n))
}

fn small_radicand(value: &Rational) -> Option<(i64, i64)> {
    Some((
        small_positive(value.numerator())?,
        small_positive(value.denominator())?,
    ))
}

fn extract_square(mut value: i64) -> (i64, i64) {
    let mut coefficient = 1;
    let mut divisor = 2;
    while divisor * divisor <= value {
        let square = divisor * divisor;
        while value % square == 0 {
            value /= square;
            coefficient *= divisor;
        }
        divisor += 1;
    }
    (coefficient, value)
}

fn is_square_free(value: i64) -> bool {
    let mut divisor = 2;
    while divisor * divisor <= value {
        if value % (divisor * divisor) == 0 {
            return false;
        }
        divisor += 1;
    }
    true
}

fn factor_radical(value: &Rational) -> Option<ScaledRadical> {
    if let Some(coefficient) = value.exact_sqrt() {
        return Some(ScaledRadical {
            coefficient,
            radicand: Integer::one().into(),
        });
    }
    let (n, d) = small_radicand(value)?;
    let (a, u) = extract_square(n);
    let (b, v) = extract_square(d);
    Some(ScaledRadical {
        coefficient: Rational::new(a.into(), b.into()).ok()?,
        radicand: Rational::new(u.into(), v.into()).ok()?,
    })
}

fn verify_radical_factor(value: &Rational, claim: &ScaledRadical) -> bool {
    if !bounded_scalar(&claim.coefficient)
        || !bounded_scalar(&claim.radicand)
        || claim.coefficient.numerator() < &Integer::zero()
    {
        return false;
    }
    if claim.coefficient.numerator().is_zero() {
        return value.numerator().is_zero()
            && claim.radicand == Rational::from(Integer::one());
    }
    let Some((n, d)) = small_radicand(&claim.radicand) else {
        return false;
    };
    is_square_free(n)
        && is_square_free(d)
        && (&claim.coefficient * &claim.coefficient) * claim.radicand.clone() == *value
}

impl DomainPreconditionReport {
    /// Bounded real radical simplification. Exact rational square roots are
    /// admitted within the scalar limit. For nonsquares, factor extraction
    /// requires reduced numerator and denominator at most 1,000,000 each.
    /// Existing exact algebraic roots remain available outside this bound.
    pub fn simplify_radical(
        source: &RadicalOperation,
        assumptions: &Assumptions,
    ) -> Result<RadicalSimplificationClaim, DomainPreconditionError> {
        let requirements = radical_requirements(source, assumptions)?;
        let value = if requirement_status(&requirements) == DomainPreconditionStatus::Refuted {
            RadicalSimplificationValue::Undefined
        } else if let Some(literal) = radical_literal(source)? {
            factor_radical(&literal).map_or(
                RadicalSimplificationValue::Unsupported,
                RadicalSimplificationValue::Exact,
            )
        } else if let RadicalOperation::Root(radicand) = source
            && let Some(base) = square_base(radicand.expression())
        {
            RadicalSimplificationValue::Symbolic(radicand.rebuild_with_expression(
                Expr::abs(base.clone()),
                MAX_NODES,
                MAX_CONDITIONS,
            )?)
        } else {
            RadicalSimplificationValue::Unsupported
        };
        Ok(RadicalSimplificationClaim {
            source: source.clone(),
            requirements,
            value,
        })
    }

    /// Verify the source requirements, positive branch, exact squared identity,
    /// and square-freeness independently of the extraction procedure.
    pub fn verify_radical_simplification(
        source: &RadicalOperation,
        assumptions: &Assumptions,
        claim: &RadicalSimplificationClaim,
    ) -> Result<bool, DomainPreconditionError> {
        let requirements = radical_requirements(source, assumptions)?;
        radical_requirements(&claim.source, assumptions)?;
        if claim.source != *source || claim.requirements != requirements {
            return Ok(false);
        }
        if requirement_status(&requirements) == DomainPreconditionStatus::Refuted {
            return Ok(claim.value == RadicalSimplificationValue::Undefined);
        }
        if let Some(literal) = radical_literal(source)? {
            return Ok(match &claim.value {
                RadicalSimplificationValue::Exact(value) => {
                    (literal.exact_sqrt().is_some() || small_radicand(&literal).is_some())
                        && verify_radical_factor(&literal, value)
                }
                RadicalSimplificationValue::Unsupported => {
                    literal.exact_sqrt().is_none() && small_radicand(&literal).is_none()
                }
                _ => false,
            });
        }
        if let RadicalOperation::Root(radicand) = source
            && let Some(base) = square_base(radicand.expression())
        {
            let RadicalSimplificationValue::Symbolic(value) = &claim.value else {
                return Ok(false);
            };
            Self::check_bound(value, ScalarDomain::Real, assumptions)?;
            return Ok(value.expression() == &Expr::abs(base.clone())
                && value.conditions() == radicand.conditions());
        }
        Ok(claim.value == RadicalSimplificationValue::Unsupported)
    }
}

#[cfg(test)]
mod radical_factor_tests {
    use super::*;

    fn bound(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(
            expression,
            ScalarDomain::Real,
            MAX_NODES,
            MAX_CONDITIONS,
        )
        .unwrap()
    }

    fn q(n: i64, d: i64) -> Rational {
        Rational::new(n.into(), d.into()).unwrap()
    }

    fn exact(n: i64, d: i64, u: i64, v: i64) -> RadicalSimplificationValue {
        RadicalSimplificationValue::Exact(ScaledRadical {
            coefficient: q(n, d),
            radicand: q(u, v),
        })
    }

    fn checked(source: &RadicalOperation) -> RadicalSimplificationClaim {
        let assumptions = Assumptions::new();
        let claim = DomainPreconditionReport::simplify_radical(source, &assumptions).unwrap();
        assert!(
            DomainPreconditionReport::verify_radical_simplification(source, &assumptions, &claim)
                .unwrap()
        );
        claim
    }

    #[test]
    fn exact_square_factors_and_quotients() {
        for (radicand, expected) in [
            (q(8, 1), exact(2, 1, 2, 1)),
            (q(72, 25), exact(6, 5, 2, 1)),
            (q(0, 1), exact(0, 1, 1, 1)),
            (q(1_000_000, 1), exact(1000, 1, 1, 1)),
            (q(1_000_001, 1), RadicalSimplificationValue::Unsupported),
            (q(-2, 1), RadicalSimplificationValue::Undefined),
        ] {
            assert_eq!(
                checked(&RadicalOperation::Root(bound(radicand.into()))).value,
                expected
            );
        }
        let numerator = bound(18.into());
        for (denominator, expected) in [
            (2, exact(3, 1, 1, 1)),
            (0, RadicalSimplificationValue::Undefined),
            (-2, RadicalSimplificationValue::Undefined),
        ] {
            assert_eq!(
                checked(&RadicalOperation::Quotient {
                    numerator: numerator.clone(),
                    denominator: bound(denominator.into()),
                })
                .value,
                expected
            );
        }
    }

    #[test]
    fn radical_verifier_rejects_wrong_sign_square_factor_and_source_history() {
        let x = Expr::from(mathema::Symbol::new("x").unwrap());
        let hole = bound(0.into()).divide(bound(x.clone()), 16).unwrap();
        let radicand = DomainExpression::add([hole, bound(8.into())], 16).unwrap();
        let source = RadicalOperation::Root(radicand);
        let claim = checked(&source);
        assert_eq!(claim.value, exact(2, 1, 2, 1));
        assert_eq!(claim.status(), DomainPreconditionStatus::Blocked);
        let assumptions = Assumptions::new();
        for value in [exact(-2, 1, 2, 1), exact(1, 1, 8, 1), exact(3, 1, 2, 1)] {
            let mut forged = claim.clone();
            forged.value = value;
            assert!(
                !DomainPreconditionReport::verify_radical_simplification(
                    &source,
                    &assumptions,
                    &forged,
                )
                .unwrap()
            );
        }
        let mut forged = claim;
        forged.requirements.clear();
        assert!(
            !DomainPreconditionReport::verify_radical_simplification(
                &source,
                &assumptions,
                &forged,
            )
            .unwrap()
        );
        let square = RadicalOperation::Root(bound(Expr::pow(x.clone(), 2.into())));
        assert_eq!(
            checked(&square).value,
            RadicalSimplificationValue::Symbolic(bound(Expr::abs(x.clone())))
        );
        assert_eq!(
            checked(&RadicalOperation::Root(bound(x))).value,
            RadicalSimplificationValue::Unsupported
        );
    }
}

#[cfg(test)]
mod real_analytic_domain_tests {
    use super::*;
    use mathema::Symbol;

    fn bound(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(
            expression,
            ScalarDomain::Real,
            MAX_NODES,
            MAX_CONDITIONS,
        )
        .unwrap()
    }

    fn x() -> Expr {
        Symbol::new("x").unwrap().into()
    }

    fn power(base: Expr, exponent: Expr) -> RealAnalyticOperation {
        RealAnalyticOperation::Power {
            base: bound(base),
            exponent: bound(exponent),
        }
    }

    fn ratio(p: i32, q: i32) -> Expr {
        Rational::new(p.into(), q.into()).unwrap().into()
    }

    fn claim(operation: &RealAnalyticOperation) -> RealAnalyticDomainClaim {
        let assumptions = Assumptions::new();
        let claim =
            DomainPreconditionReport::real_analytic_domain(operation, &assumptions).unwrap();
        assert!(
            DomainPreconditionReport::verify_real_analytic_domain(operation, &assumptions, &claim)
                .unwrap()
        );
        claim
    }

    #[test]
    fn variable_power_admits_only_the_positive_base_branch() {
        use DomainPreconditionStatus::{Blocked, Conditional, Proven, Refuted};
        for (base, status) in [(2, Proven), (0, Refuted), (-2, Refuted)] {
            let result = claim(&power(base.into(), x()));
            assert_eq!(result.branch, RealAnalyticBranch::PositiveBasePower);
            assert_eq!(result.source_status(), status);
            assert_eq!(result.derivative_status(), status);
        }
        let operation = power(x(), x());
        assert_eq!(claim(&operation).source_status(), Blocked);
        let assumptions = Assumptions::from_conditions([Condition::Positive(x())]).unwrap();
        let result =
            DomainPreconditionReport::real_analytic_domain(&operation, &assumptions).unwrap();
        assert_eq!(result.source_status(), Conditional);
        assert_eq!(result.derivative_status(), Conditional);
        assert!(
            !DomainPreconditionReport::verify_real_analytic_domain(
                &operation,
                &Assumptions::new(),
                &result,
            )
            .unwrap()
        );
    }

    #[test]
    fn integer_convention_is_unchanged_including_zero_to_zero() {
        use DomainPreconditionStatus::{Proven, Refuted};
        for (base, exponent, status) in [
            (-2, -1, Proven),
            (-2, 0, Proven),
            (0, 0, Refuted),
            (0, -1, Refuted),
            (0, 1, Proven),
            (0, 2, Proven),
        ] {
            let result = claim(&power(base.into(), exponent.into()));
            assert_eq!(result.branch, RealAnalyticBranch::IntegerPower);
            assert_eq!(result.source_status(), status);
            assert_eq!(result.derivative_status(), status);
        }
        assert_eq!(
            bound(x()).pow(bound(ratio(1, 2)), 16),
            Err(DefinednessError::UnsupportedExponent)
        );
    }

    #[test]
    fn rational_power_real_branches_and_zero_boundaries() {
        use DomainPreconditionStatus::{Proven, Refuted};
        for (base, p, q, source, derivative) in [
            (-8, 1, 3, Proven, Proven),
            (-8, 2, 3, Proven, Proven),
            (-8, -1, 3, Proven, Proven),
            (0, 1, 3, Proven, Refuted),
            (0, 4, 3, Proven, Refuted),
            (0, -1, 3, Refuted, Refuted),
            (-4, 1, 2, Refuted, Refuted),
            (0, 1, 2, Proven, Refuted),
            (0, -1, 2, Refuted, Refuted),
            (4, -1, 2, Proven, Proven),
        ] {
            let result = claim(&power(base.into(), ratio(p, q)));
            assert_eq!(result.source_status(), source);
            assert_eq!(result.derivative_status(), derivative);
            assert_eq!(
                result.branch,
                if q % 2 == 0 {
                    RealAnalyticBranch::EvenDenominatorPower
                } else {
                    RealAnalyticBranch::OddDenominatorPower
                }
            );
        }
        let reduced = claim(&power((-8).into(), ratio(2, 6)));
        assert_eq!(reduced.branch, RealAnalyticBranch::OddDenominatorPower);
    }

    #[test]
    fn nonnegative_is_distinct_from_positive_and_never_guessed() {
        use DomainPreconditionStatus::{Blocked, Conditional, Proven};
        let operation = power(x(), ratio(1, 2));
        let result = claim(&operation);
        assert_eq!(result.source_status(), Blocked);
        assert_eq!(
            result.source_requirements,
            vec![(
                RealAnalyticRequirement::NonNegative(x()),
                ConditionStatus::Unknown
            )]
        );
        assert_eq!(result.derivative_requirements.len(), 2);
        let assumptions = Assumptions::from_conditions([Condition::Positive(x())]).unwrap();
        let result =
            DomainPreconditionReport::real_analytic_domain(&operation, &assumptions).unwrap();
        assert_eq!(result.source_status(), Conditional);
        assert_eq!(result.derivative_status(), Conditional);
        let square = claim(&power(Expr::pow(x(), 2.into()), ratio(1, 2)));
        assert_eq!(square.source_status(), Proven);
        assert_eq!(square.derivative_status(), Blocked);
    }

    #[test]
    fn normalized_operands_keep_both_histories() {
        let y: Expr = Symbol::new("y").unwrap().into();
        let cancelled = |denominator: Expr, value: Expr| {
            let erased = bound(0.into()).divide(bound(denominator), 16).unwrap();
            DomainExpression::add([erased, bound(value)], 16).unwrap()
        };
        let operation = RealAnalyticOperation::Power {
            base: cancelled(x(), 4.into()),
            exponent: cancelled(y.clone(), ratio(1, 2)),
        };
        let result = claim(&operation);
        assert_eq!(result.source_status(), DomainPreconditionStatus::Blocked);
        for expr in [x(), y] {
            let required = (
                RealAnalyticRequirement::Condition(Condition::NonZero(expr)),
                ConditionStatus::Unknown,
            );
            assert!(result.source_requirements.contains(&required));
            assert!(result.derivative_requirements.contains(&required));
        }
        assert!(
            !DomainPreconditionReport::verify_real_analytic_domain(
                &power(4.into(), ratio(1, 2)),
                &Assumptions::new(),
                &result,
            )
            .unwrap()
        );
    }

    #[test]
    fn log_abs_accepts_negative_arguments_but_not_zero() {
        for (argument, status) in [
            (-1, DomainPreconditionStatus::Proven),
            (0, DomainPreconditionStatus::Refuted),
            (1, DomainPreconditionStatus::Proven),
        ] {
            let result = claim(&RealAnalyticOperation::LogAbs {
                argument: bound(argument.into()),
            });
            assert_eq!(result.branch, RealAnalyticBranch::LogAbs);
            assert_eq!(result.source_status(), status);
            assert_eq!(result.source_requirements, result.derivative_requirements);
        }
        let result = claim(&RealAnalyticOperation::LogAbs {
            argument: bound(x()),
        });
        assert_eq!(
            result.source_requirements,
            vec![(
                RealAnalyticRequirement::Condition(Condition::NonZero(x())),
                ConditionStatus::Unknown,
            )]
        );
    }

    #[test]
    fn verification_rejects_forged_branch_guards_and_status() {
        let operation = power(x(), ratio(1, 2));
        let original = claim(&operation);
        let verify = |candidate: &RealAnalyticDomainClaim| {
            DomainPreconditionReport::verify_real_analytic_domain(
                &operation,
                &Assumptions::new(),
                candidate,
            )
            .unwrap()
        };
        let mut forged = original.clone();
        forged.branch = RealAnalyticBranch::OddDenominatorPower;
        assert!(!verify(&forged));
        let mut forged = original.clone();
        forged.derivative_requirements.pop();
        assert!(!verify(&forged));
        let mut forged = original.clone();
        forged.source_requirements[0].1 = ConditionStatus::Proven;
        assert!(!verify(&forged));
        let mut forged = original;
        forged.source = power(x(), ratio(1, 3));
        assert!(!verify(&forged));
    }

    #[test]
    fn strict_admission_refuses_external_history_and_other_domains() {
        let external =
            DomainExpression::with_conditions(x(), [Condition::NonZero(x())], 16, 16).unwrap();
        let rebound = DomainExpression::add([external, bound(0.into())], 16).unwrap();
        let operation = RealAnalyticOperation::LogAbs { argument: rebound };
        assert_eq!(
            DomainPreconditionReport::real_analytic_domain(&operation, &Assumptions::new()),
            Err(DomainPreconditionError::UnboundSource)
        );
        let unbound = DomainExpression::from_expr(x(), 16).unwrap();
        let operation = RealAnalyticOperation::Power {
            base: bound(2.into()),
            exponent: unbound,
        };
        assert_eq!(
            DomainPreconditionReport::real_analytic_domain(&operation, &Assumptions::new()),
            Err(DomainPreconditionError::UnboundSource)
        );
        let complex =
            DomainExpression::from_expr_in_domain(x(), ScalarDomain::Complex, 16, 16).unwrap();
        let operation = RealAnalyticOperation::LogAbs { argument: complex };
        assert!(
            DomainPreconditionReport::real_analytic_domain(&operation, &Assumptions::new())
                .is_err()
        );
    }

    #[test]
    fn contradicted_nested_premise_cannot_prove_a_branch() {
        let invalid = Expr::pow(0.into(), (-1).into());
        let assumptions = Assumptions::from_conditions([Condition::Positive(invalid)]).unwrap();
        let operation = power(2.into(), x());
        let result =
            DomainPreconditionReport::real_analytic_domain(&operation, &assumptions).unwrap();
        assert_eq!(result.source_status(), DomainPreconditionStatus::Refuted);
    }

    #[test]
    fn bounds_refuse_large_rational_exponents_and_combined_trees() {
        for exponent in [ratio(33, 2), ratio(-33, 2), ratio(1, 33)] {
            assert_eq!(
                DomainPreconditionReport::real_analytic_domain(
                    &power(2.into(), exponent),
                    &Assumptions::new(),
                ),
                Err(DefinednessError::UnsupportedExponent.into())
            );
        }
        let wide = Expr::add((0..1_100).map(|_| x()));
        let operation = power(wide.clone(), wide);
        assert_eq!(
            DomainPreconditionReport::real_analytic_domain(&operation, &Assumptions::new()),
            Err(DefinednessError::NodeLimitExceeded.into())
        );
    }
}
