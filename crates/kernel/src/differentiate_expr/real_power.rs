//! Checked local real-power differentiation over separately bound operands.
//! This does not admit fractional or variable powers into DomainExpression.

use std::{error::Error, fmt};

use mathema::{
    Condition, DefinednessError, DomainExpression, Expr, ExprView, Integer, Rational, ScalarDomain,
    Symbol,
};

use super::{DerivativeRuleId, SymbolicDerivative, trusted_real_source};
use crate::{
    Assumptions, ConditionStatus, DomainPreconditionError, DomainPreconditionReport,
    DomainPreconditionStatus, EvaluationContext, EvaluationError, ResourceLimitKind,
    budget::WorkBudget,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RealPowerDerivativeBranch {
    PositiveBasePower,
    OddDenominatorPower,
    EvenDenominatorPower,
}

/// Requirements of the selected branch, not unconditional facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowerDerivativeRequirement {
    Condition(Condition),
    NonNegative(Expr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RealPowerDerivativeError {
    UnsupportedExponent,
    OutsideSourceDomain,
    OutsideDerivativeDomain,
    InvalidEvidence,
    Domain(DomainPreconditionError),
    Evaluation(EvaluationError),
}

impl fmt::Display for RealPowerDerivativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedExponent => f.write_str("unsupported real power exponent"),
            Self::OutsideSourceDomain => f.write_str("outside the selected real power branch"),
            Self::OutsideDerivativeDomain => {
                f.write_str("outside the supported local derivative domain")
            }
            Self::InvalidEvidence => f.write_str("invalid real power derivative evidence"),
            Self::Domain(error) => error.fmt(f),
            Self::Evaluation(error) => error.fmt(f),
        }
    }
}

impl Error for RealPowerDerivativeError {}

impl From<EvaluationError> for RealPowerDerivativeError {
    fn from(error: EvaluationError) -> Self {
        Self::Evaluation(error)
    }
}

impl From<DomainPreconditionError> for RealPowerDerivativeError {
    fn from(error: DomainPreconditionError) -> Self {
        Self::Domain(error)
    }
}

impl From<DefinednessError> for RealPowerDerivativeError {
    fn from(error: DefinednessError) -> Self {
        Self::Domain(error.into())
    }
}

type PowerResult<T> = Result<T, RealPowerDerivativeError>;

/// The logarithmic branch records the actual derivative of exp(v log(u)).
/// The rational branch records the independently checked derivative of u.
/// The outer power rule is checked against these records, not sampled values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealPowerDerivativeEvidence {
    Logarithmic {
        expansion: SymbolicDerivative,
        cancelled_self_power: bool,
    },
    Rational {
        base_derivative: SymbolicDerivative,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealPowerDerivative {
    base: DomainExpression,
    exponent: DomainExpression,
    variable: Symbol,
    branch: RealPowerDerivativeBranch,
    source_requirements: Vec<PowerDerivativeRequirement>,
    derivative_requirements: Vec<PowerDerivativeRequirement>,
    derivative: Expr,
    evidence: RealPowerDerivativeEvidence,
}

impl RealPowerDerivative {
    pub fn base(&self) -> &DomainExpression {
        &self.base
    }

    pub fn exponent(&self) -> &DomainExpression {
        &self.exponent
    }

    pub fn variable(&self) -> &Symbol {
        &self.variable
    }

    pub fn branch(&self) -> RealPowerDerivativeBranch {
        self.branch
    }

    pub fn source_requirements(&self) -> &[PowerDerivativeRequirement] {
        &self.source_requirements
    }

    pub fn derivative_requirements(&self) -> &[PowerDerivativeRequirement] {
        &self.derivative_requirements
    }

    pub fn derivative(&self) -> &Expr {
        &self.derivative
    }

    pub fn evidence(&self) -> &RealPowerDerivativeEvidence {
        &self.evidence
    }
}

struct Contract {
    branch: RealPowerDerivativeBranch,
    source: Vec<PowerDerivativeRequirement>,
    derivative: Vec<PowerDerivativeRequirement>,
}

fn add_requirement(
    requirements: &mut Vec<PowerDerivativeRequirement>,
    requirement: PowerDerivativeRequirement,
    limit: usize,
) -> PowerResult<()> {
    if !requirements.contains(&requirement) {
        if requirements.len() >= limit {
            return Err(EvaluationError::Limit(ResourceLimitKind::RationalConditions).into());
        }
        requirements.push(requirement);
    }
    Ok(())
}

fn inspect_expression(
    context: &EvaluationContext,
    expression: &Expr,
    meter: &mut WorkBudget,
) -> PowerResult<u64> {
    context.check_expression(expression)?;
    let mut size = 0u64;
    let mut pending = vec![expression];
    while let Some(node) = pending.pop() {
        meter.charge(1)?;
        size += 1;
        match node.view() {
            ExprView::Add(children) | ExprView::Mul(children) => pending.extend(children.iter()),
            ExprView::Function { argument, .. } => pending.push(argument),
            ExprView::Pow { base, exponent } => {
                pending.push(base);
                pending.push(exponent);
            }
            _ => {}
        }
    }
    Ok(size)
}

fn function(
    context: &EvaluationContext,
    name: &str,
    argument: DomainExpression,
) -> PowerResult<DomainExpression> {
    Ok(DomainExpression::function(
        Symbol::new(name).expect("builtin name is nonempty"),
        argument,
        ScalarDomain::Real,
        context.limits().max_rational_conditions,
    )?)
}

fn bound_report(
    context: &EvaluationContext,
    source: &DomainExpression,
    meter: &mut WorkBudget,
) -> PowerResult<DomainPreconditionReport> {
    if !trusted_real_source(source, ScalarDomain::Real) {
        return Err(DomainPreconditionError::UnboundSource.into());
    }
    let limits = context.limits();
    if source.conditions().len() > limits.max_rational_conditions {
        return Err(EvaluationError::Limit(ResourceLimitKind::RationalConditions).into());
    }
    inspect_expression(context, source.expression(), meter)?;
    for condition in source.conditions() {
        inspect_expression(context, condition.expression(), meter)?;
    }
    let report =
        DomainPreconditionReport::check_bound(source, ScalarDomain::Real, &Assumptions::new())?;
    for (condition, _) in report.conditions() {
        inspect_expression(context, condition.expression(), meter)?;
    }
    Ok(report)
}

fn guard_status(
    context: &EvaluationContext,
    base: &DomainExpression,
    positive: bool,
    meter: &mut WorkBudget,
) -> PowerResult<ConditionStatus> {
    let argument = if positive {
        base.clone()
    } else {
        function(context, "abs", base.clone())?
    };
    let logarithm = function(context, "log", argument)?;
    let condition = if positive {
        Condition::Positive(base.expression().clone())
    } else {
        Condition::NonZero(base.expression().clone())
    };
    bound_report(context, &logarithm, meter)?
        .conditions()
        .iter()
        .find_map(|(candidate, status)| (candidate == &condition).then_some(*status))
        .ok_or(RealPowerDerivativeError::InvalidEvidence)
}

fn power_contract(
    context: &EvaluationContext,
    base: &DomainExpression,
    exponent: &DomainExpression,
    meter: &mut WorkBudget,
) -> PowerResult<Contract> {
    use PowerDerivativeRequirement as Requirement;
    use RealPowerDerivativeBranch as Branch;
    use RealPowerDerivativeError as E;

    let limit = context.limits().max_rational_conditions;
    let mut source = Vec::new();
    for operand in [base, exponent] {
        let report = bound_report(context, operand, meter)?;
        if report.status() == DomainPreconditionStatus::Refuted {
            return Err(E::OutsideSourceDomain);
        }
        for (condition, _) in report.conditions() {
            add_requirement(
                &mut source,
                Requirement::Condition(condition.clone()),
                limit,
            )?;
        }
    }

    let u = base.expression();
    let positive = || Requirement::Condition(Condition::Positive(u.clone()));
    let nonzero = || Requirement::Condition(Condition::NonZero(u.clone()));
    let (branch, source_guard, derivative_guard, needs_positive) =
        match exponent.expression().view() {
            ExprView::Integer(_) => return Err(E::UnsupportedExponent),
            ExprView::Rational(q) => {
                let p = q.numerator();
                let d = q.denominator();
                let bound = Integer::from(32);
                if p < &(-&bound) || p > &bound || d > &bound || d <= &Integer::one() {
                    return Err(E::UnsupportedExponent);
                }
                let negative = p < &Integer::zero();
                if d.modulo_u32(2) == Some(0) {
                    (
                        Branch::EvenDenominatorPower,
                        Some(if negative {
                            positive()
                        } else {
                            Requirement::NonNegative(u.clone())
                        }),
                        positive(),
                        true,
                    )
                } else {
                    (
                        Branch::OddDenominatorPower,
                        negative.then(nonzero),
                        nonzero(),
                        false,
                    )
                }
            }
            _ => (
                Branch::PositiveBasePower,
                Some(positive()),
                positive(),
                true,
            ),
        };

    let status = guard_status(context, base, needs_positive, meter)?;
    if let Some(guard) = source_guard {
        if status == ConditionStatus::Refuted {
            match guard {
                Requirement::NonNegative(_) => {
                    if guard_status(context, base, false, meter)? == ConditionStatus::Proven {
                        return Err(E::OutsideSourceDomain);
                    }
                }
                _ => return Err(E::OutsideSourceDomain),
            }
        }
        add_requirement(&mut source, guard, limit)?;
    }
    if status == ConditionStatus::Refuted {
        return Err(E::OutsideDerivativeDomain);
    }
    let mut derivative = source.clone();
    add_requirement(&mut derivative, derivative_guard, limit)?;
    Ok(Contract {
        branch,
        source,
        derivative,
    })
}

fn expansion_source(
    context: &EvaluationContext,
    base: &DomainExpression,
    exponent: &DomainExpression,
) -> PowerResult<DomainExpression> {
    let logarithm = function(context, "log", base.clone())?;
    let product = DomainExpression::multiply(
        [exponent.clone(), logarithm],
        context.limits().max_rational_conditions,
    )?;
    function(context, "exp", product)
}

fn exponential_inner_derivative(proof: &SymbolicDerivative) -> PowerResult<&Expr> {
    let ExprView::Function { name, argument } = proof.original().view() else {
        return Err(RealPowerDerivativeError::InvalidEvidence);
    };
    if name.name() != "exp" {
        return Err(RealPowerDerivativeError::InvalidEvidence);
    }
    let inner = proof
        .steps()
        .iter()
        .rev()
        .nth(1)
        .ok_or(RealPowerDerivativeError::InvalidEvidence)?;
    if inner.before() != argument
        || proof.steps().last().map(|step| step.rule()) != Some(DerivativeRuleId::ExponentialChain)
    {
        return Err(RealPowerDerivativeError::InvalidEvidence);
    }
    Ok(inner.derivative())
}

fn is_selected_self_power(base: &Expr, exponent: &Expr, variable: &Symbol) -> bool {
    base == exponent && matches!(base.view(), ExprView::Symbol(name) if name == variable)
}

fn rational_chain(base: &Expr, power: &Rational, inner: &Expr) -> Expr {
    Expr::mul([
        Expr::from(power.clone()),
        Expr::pow(
            base.clone(),
            Expr::from(power - &Rational::from(Integer::one())),
        ),
        inner.clone(),
    ])
}

fn check_trace(
    context: &EvaluationContext,
    source: &DomainExpression,
    variable: &Symbol,
    proof: &SymbolicDerivative,
    meter: &mut WorkBudget,
) -> PowerResult<()> {
    let nodes = inspect_expression(context, source.expression(), meter)?;
    meter.charge(nodes.saturating_pow(2))?;
    if proof.steps().len() > context.limits().max_expression_nodes {
        return Err(EvaluationError::Limit(ResourceLimitKind::ExpressionNodes).into());
    }
    for step in proof.steps() {
        inspect_expression(context, step.before(), meter)?;
        inspect_expression(context, step.derivative(), meter)?;
        if let ExprView::Pow { exponent, .. } = step.before().view()
            && let ExprView::Integer(n) = exponent.view()
            && n > &Integer::from(context.limits().max_symbolic_power)
        {
            return Err(EvaluationError::Limit(ResourceLimitKind::SymbolicPower).into());
        }
    }
    proof
        .verify_against_source(source, variable, ScalarDomain::Real)
        .map_err(EvaluationError::from)?;
    Ok(())
}

impl EvaluationContext {
    /// Nonliteral exponents use the positive-base exponential representation.
    /// Reduced noninteger literal powers use the bounded real odd/even branch.
    /// Integer powers retain their existing, separate native entrypoints.
    /// The returned expression is meaningful only under its typed requirements.
    pub fn differentiate_real_power(
        &self,
        base: &DomainExpression,
        exponent: &DomainExpression,
        variable: &Symbol,
    ) -> PowerResult<RealPowerDerivative> {
        let mut meter = WorkBudget::new(self.limits());
        let contract = power_contract(self, base, exponent, &mut meter)?;
        if variable.name().len() > 4096 {
            return Err(DomainPreconditionError::NameLimit.into());
        }
        let u = base.expression();
        let v = exponent.expression();
        let (derivative, evidence) = match v.view() {
            ExprView::Rational(q) => {
                let proof =
                    self.differentiate_domain_expression(base, variable, ScalarDomain::Real)?;
                (
                    rational_chain(u, q, proof.derivative()),
                    RealPowerDerivativeEvidence::Rational {
                        base_derivative: proof,
                    },
                )
            }
            _ => {
                let source = expansion_source(self, base, exponent)?;
                let proof =
                    self.differentiate_domain_expression(&source, variable, ScalarDomain::Real)?;
                let cancelled_self_power = is_selected_self_power(u, v, variable);
                let gradient = if cancelled_self_power {
                    Expr::add([Expr::log(u.clone()), Expr::from(1)])
                } else {
                    exponential_inner_derivative(&proof)?.clone()
                };
                (
                    Expr::mul([Expr::pow(u.clone(), v.clone()), gradient]),
                    RealPowerDerivativeEvidence::Logarithmic {
                        expansion: proof,
                        cancelled_self_power,
                    },
                )
            }
        };
        let result = RealPowerDerivative {
            base: base.clone(),
            exponent: exponent.clone(),
            variable: variable.clone(),
            branch: contract.branch,
            source_requirements: contract.source,
            derivative_requirements: contract.derivative,
            derivative,
            evidence,
        };
        self.verify_real_power_derivative(base, exponent, variable, &result)?;
        Ok(result)
    }

    /// Binds both original operands and reconstructs the selected local rule
    /// from verified child derivatives and exact branch requirements.
    pub fn verify_real_power_derivative(
        &self,
        base: &DomainExpression,
        exponent: &DomainExpression,
        variable: &Symbol,
        result: &RealPowerDerivative,
    ) -> PowerResult<()> {
        use RealPowerDerivativeError as E;

        let mut meter = WorkBudget::new(self.limits());
        let contract = power_contract(self, base, exponent, &mut meter)?;
        if variable.name().len() > 4096 {
            return Err(DomainPreconditionError::NameLimit.into());
        }
        if &result.base != base
            || &result.exponent != exponent
            || &result.variable != variable
            || result.branch != contract.branch
            || result.source_requirements != contract.source
            || result.derivative_requirements != contract.derivative
        {
            return Err(E::InvalidEvidence);
        }
        inspect_expression(self, &result.derivative, &mut meter)?;
        let u = base.expression();
        let v = exponent.expression();
        let expected = match (&result.evidence, v.view()) {
            (RealPowerDerivativeEvidence::Rational { base_derivative }, ExprView::Rational(q)) => {
                check_trace(self, base, variable, base_derivative, &mut meter)?;
                let reduced_power = q - &Rational::from(Integer::one());
                self.check_rational(&reduced_power)?;
                Expr::mul([
                    base_derivative.derivative().clone(),
                    Expr::pow(u.clone(), reduced_power.into()),
                    q.clone().into(),
                ])
            }
            (
                RealPowerDerivativeEvidence::Logarithmic {
                    expansion,
                    cancelled_self_power,
                },
                _,
            ) if contract.branch == RealPowerDerivativeBranch::PositiveBasePower => {
                let source = expansion_source(self, base, exponent)?;
                check_trace(self, &source, variable, expansion, &mut meter)?;
                let gradient = exponential_inner_derivative(expansion)?;
                let expected_gradient = if *cancelled_self_power {
                    // On the positive branch x * (1/x) is exactly one.
                    if !is_selected_self_power(u, v, variable)
                        || gradient
                            != &Expr::add([
                                Expr::log(u.clone()),
                                Expr::mul([u.clone(), Expr::pow(u.clone(), Expr::from(-1))]),
                            ])
                    {
                        return Err(E::InvalidEvidence);
                    }
                    Expr::add([Expr::from(1), Expr::log(u.clone())])
                } else {
                    if is_selected_self_power(u, v, variable) {
                        return Err(E::InvalidEvidence);
                    }
                    gradient.clone()
                };
                Expr::mul([expected_gradient, Expr::pow(u.clone(), v.clone())])
            }
            _ => return Err(E::InvalidEvidence),
        };
        if result.derivative != expected {
            return Err(E::InvalidEvidence);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variable() -> Symbol {
        Symbol::new("x").unwrap()
    }

    fn x() -> Expr {
        variable().into()
    }

    fn real(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(expression, ScalarDomain::Real, 128, 16).unwrap()
    }

    fn ratio(p: i32, q: i32) -> Expr {
        Rational::new(p.into(), q.into()).unwrap().into()
    }

    #[test]
    fn positive_base_self_and_composite_powers() {
        let context = EvaluationContext::default();
        let source = real(x());
        let result = context
            .differentiate_real_power(&source, &source, &variable())
            .unwrap();
        assert_eq!(
            result.derivative(),
            &Expr::mul([
                Expr::pow(x(), x()),
                Expr::add([Expr::log(x()), Expr::from(1)])
            ])
        );
        let positive = PowerDerivativeRequirement::Condition(Condition::Positive(x()));
        assert_eq!(result.source_requirements(), &[positive.clone()]);
        assert_eq!(result.derivative_requirements(), &[positive]);
        assert!(matches!(
            result.evidence(),
            RealPowerDerivativeEvidence::Logarithmic {
                cancelled_self_power: true,
                ..
            }
        ));
        assert_eq!(
            context.verify_real_power_derivative(&source, &source, &variable(), &result),
            Ok(())
        );

        let u = Expr::add([x(), Expr::from(1)]);
        let v = Expr::pow(x(), Expr::from(2));
        let base = real(u.clone());
        let exponent = real(v.clone());
        let result = context
            .differentiate_real_power(&base, &exponent, &variable())
            .unwrap();
        let gradient = Expr::add([
            Expr::mul([Expr::from(2), x(), Expr::log(u.clone())]),
            Expr::mul([v.clone(), Expr::pow(u.clone(), Expr::from(-1))]),
        ]);
        assert_eq!(result.derivative(), &Expr::mul([Expr::pow(u, v), gradient]));
        let RealPowerDerivativeEvidence::Logarithmic { expansion, .. } = result.evidence() else {
            panic!("missing logarithmic evidence");
        };
        assert!(
            expansion
                .steps()
                .iter()
                .any(|step| step.rule() == DerivativeRuleId::Product)
        );
        assert_eq!(
            expansion.steps().last().unwrap().rule(),
            DerivativeRuleId::ExponentialChain
        );
    }

    #[test]
    fn fractional_power_branches_distinguish_function_and_derivative_domains() {
        use PowerDerivativeRequirement as R;
        let context = EvaluationContext::default();
        let base = real(x());
        let half = real(ratio(1, 2));
        let result = context
            .differentiate_real_power(&base, &half, &variable())
            .unwrap();
        assert_eq!(
            result.branch(),
            RealPowerDerivativeBranch::EvenDenominatorPower
        );
        assert_eq!(
            result.derivative(),
            &Expr::mul([ratio(1, 2), Expr::pow(x(), ratio(-1, 2))])
        );
        assert_eq!(result.source_requirements(), &[R::NonNegative(x())]);
        assert_eq!(
            result.derivative_requirements(),
            &[R::NonNegative(x()), R::Condition(Condition::Positive(x()))]
        );
        assert_eq!(
            context.differentiate_real_power(&real(Expr::from(0)), &half, &variable()),
            Err(RealPowerDerivativeError::OutsideDerivativeDomain)
        );
        assert_eq!(
            context.differentiate_real_power(&real(Expr::from(-1)), &half, &variable()),
            Err(RealPowerDerivativeError::OutsideSourceDomain)
        );
        let odd = real(ratio(2, 3));
        let result = context
            .differentiate_real_power(&base, &odd, &variable())
            .unwrap();
        assert_eq!(
            result.branch(),
            RealPowerDerivativeBranch::OddDenominatorPower
        );
        assert!(result.source_requirements().is_empty());
        assert_eq!(
            result.derivative_requirements(),
            &[R::Condition(Condition::NonZero(x()))]
        );
        assert_eq!(
            result.derivative(),
            &Expr::mul([ratio(2, 3), Expr::pow(x(), ratio(-1, 3))])
        );
        assert!(
            context
                .differentiate_real_power(&real(Expr::from(-8)), &odd, &variable())
                .is_ok()
        );
        let negative = real(ratio(-1, 3));
        let result = context
            .differentiate_real_power(&base, &negative, &variable())
            .unwrap();
        assert_eq!(
            result.source_requirements(),
            &[R::Condition(Condition::NonZero(x()))]
        );
        assert_eq!(
            result.derivative_requirements(),
            result.source_requirements()
        );
        assert_eq!(
            result.derivative(),
            &Expr::mul([ratio(-1, 3), Expr::pow(x(), ratio(-4, 3))])
        );
    }

    #[test]
    fn power_source_holes_and_adversarial_claims() {
        use PowerDerivativeRequirement as R;
        let context = EvaluationContext::default();
        let hole = Expr::add([x(), Expr::from(-1)]);
        let zero = real(Expr::from(0)).divide(real(hole.clone()), 16).unwrap();
        let base = DomainExpression::add([real(x()), zero], 16).unwrap();
        let exponent = real(x());
        let valid = context
            .differentiate_real_power(&base, &exponent, &variable())
            .unwrap();
        assert!(
            valid
                .source_requirements()
                .contains(&R::Condition(Condition::NonZero(hole)))
        );
        let mut forged = valid.clone();
        forged.source_requirements.clear();
        assert_eq!(
            context.verify_real_power_derivative(&base, &exponent, &variable(), &forged),
            Err(RealPowerDerivativeError::InvalidEvidence)
        );
        let mut forged = valid.clone();
        forged.derivative_requirements.clear();
        assert!(
            context
                .verify_real_power_derivative(&base, &exponent, &variable(), &forged)
                .is_err()
        );
        let mut forged = valid.clone();
        forged.derivative = Expr::from(1);
        assert!(
            context
                .verify_real_power_derivative(&base, &exponent, &variable(), &forged)
                .is_err()
        );
        assert!(
            context
                .verify_real_power_derivative(&real(x()), &exponent, &variable(), &valid)
                .is_err()
        );
        let mut forged = valid;
        if let RealPowerDerivativeEvidence::Logarithmic {
            cancelled_self_power,
            ..
        } = &mut forged.evidence
        {
            *cancelled_self_power = false;
        }
        assert!(
            context
                .verify_real_power_derivative(&base, &exponent, &variable(), &forged)
                .is_err()
        );
    }

    #[test]
    fn power_refusals_are_bounded_and_do_not_extend_legacy_grammar() {
        let context = EvaluationContext::default();
        let base = real(x());
        assert!(
            context
                .differentiate_real_power(&base, &real(ratio(1, 33)), &variable())
                .is_err()
        );
        assert!(
            context
                .differentiate_real_power(&base, &real(Expr::from(2)), &variable())
                .is_err()
        );
        assert!(
            context
                .differentiate_real_power(&real(Expr::from(-2)), &base, &variable())
                .is_err()
        );
        let unbound = DomainExpression::from_expr(x(), 128).unwrap();
        assert!(
            context
                .differentiate_real_power(&unbound, &base, &variable())
                .is_err()
        );
        let external =
            DomainExpression::with_conditions(Expr::from(0), [Condition::NonZero(x())], 128, 16)
                .unwrap();
        let external = DomainExpression::add([base.clone(), external], 16).unwrap();
        assert!(
            context
                .differentiate_real_power(&external, &base, &variable())
                .is_err()
        );
        assert!(
            DomainExpression::from_expr_in_domain(Expr::pow(x(), x()), ScalarDomain::Real, 128, 16)
                .is_err()
        );
        let limits = crate::ResourceLimits {
            max_work_units: 1,
            ..context.limits()
        };
        assert!(matches!(
            EvaluationContext::new(limits).differentiate_real_power(&base, &base, &variable()),
            Err(RealPowerDerivativeError::Evaluation(
                EvaluationError::Limit(ResourceLimitKind::WorkUnits)
            ))
        ));
    }
}
