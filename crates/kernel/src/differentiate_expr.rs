//! First exact symbolic differentiation rules over the immutable Expr IR.
//!
//! A derivative step is NOT an equality: it asserts a derivative relationship
//! with respect to one selected symbol. We support commutative sums, products,
//! and strictly positive integer powers, plus checked analytic chain rules.
//! Real log(abs(u)) is admitted on the original source domain where u != 0
//! and the inner derivative is supported. Standalone abs and general powers
//! remain unsupported.

pub mod real_power;

use std::error::Error;
use std::fmt;

use mathema::{
    Condition, DomainExpression, Expr, ExprView, Integer, ScalarDomain, Symbol,
    definedness_obligations_in_domain,
};

use crate::budget::WorkBudget;
use crate::{EvaluationError, Relation, ResourceLimitKind};

/// Stable mathematical differentiation rule identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DerivativeRuleId {
    Constant,
    SelectedSymbol,
    OtherSymbol,
    Sum,
    Product,
    PositiveIntegerPower,
    SineChain,
    CosineChain,
    TangentChain,
    ExponentialChain,
    LogarithmChain,
}

impl DerivativeRuleId {
    pub const fn stable_id(self) -> &'static str {
        match self {
            Self::Constant => "calculus.constant",
            Self::SelectedSymbol => "calculus.selected_symbol",
            Self::OtherSymbol => "calculus.other_symbol",
            Self::Sum => "calculus.sum",
            Self::Product => "calculus.product",
            Self::PositiveIntegerPower => "calculus.positive_integer_power",
            Self::SineChain => "calculus.sin_chain",
            Self::CosineChain => "calculus.cos_chain",
            Self::TangentChain => "calculus.tan_chain",
            Self::ExponentialChain => "calculus.exp_chain",
            Self::LogarithmChain => "calculus.log_chain",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicDifferentiationError {
    /// Zero, negative, fractional and symbolic exponents are unsupported.
    UnsupportedPower,
    UnsupportedFunction,
    MissingDomainCondition,
}

impl fmt::Display for SymbolicDifferentiationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPower => {
                f.write_str("symbolic differentiation requires positive integer exponents")
            }
            Self::UnsupportedFunction => {
                f.write_str("analytic function differentiation is unsupported in this domain")
            }
            Self::MissingDomainCondition => f.write_str("missing analytic domain restrictions"),
        }
    }
}
impl Error for SymbolicDifferentiationError {}

/// An assertion that the second Expr is the derivative of the first Expr.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DifferentiationStep {
    before: Expr,
    derivative: Expr,
    rule: DerivativeRuleId,
    relation: Relation,
}

impl DifferentiationStep {
    pub fn before(&self) -> &Expr {
        &self.before
    }

    pub fn derivative(&self) -> &Expr {
        &self.derivative
    }

    pub const fn rule(&self) -> DerivativeRuleId {
        self.rule
    }

    pub const fn relation(&self) -> Relation {
        self.relation
    }
}

/// Postorder rule record and checked derivative of an immutable expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolicDerivative {
    original: Expr,
    variable: Symbol,
    derivative: Expr,
    steps: Vec<DifferentiationStep>,
    source: Option<DomainExpression>,
    domain: Option<ScalarDomain>,
}

impl SymbolicDerivative {
    pub fn original(&self) -> &Expr {
        &self.original
    }

    pub fn variable(&self) -> &Symbol {
        &self.variable
    }

    pub fn derivative(&self) -> &Expr {
        &self.derivative
    }

    pub fn steps(&self) -> &[DifferentiationStep] {
        &self.steps
    }

    /// Symbolic prerequisites; the engine does not assert they are proven.
    pub fn conditions(&self) -> &[Condition] {
        self.source
            .as_ref()
            .map_or(&[], DomainExpression::conditions)
    }

    pub const fn domain(&self) -> Option<ScalarDomain> {
        self.domain
    }

    /// Checks the proof against the caller's original source, not just the
    /// normalized expression and the conditions stored in the proof itself.
    pub fn verify_against_source(
        &self,
        source: &DomainExpression,
        variable: &Symbol,
        domain: ScalarDomain,
    ) -> Result<(), DerivativeVerificationError> {
        if self.source.as_ref() != Some(source)
            || &self.variable != variable
            || self.domain != Some(domain)
        {
            return Err(DerivativeVerificationError::UnexpectedStep);
        }
        verify_symbolic_derivative(self)
    }
}

fn log_abs_inner(expression: &Expr) -> Option<&Expr> {
    if let ExprView::Function { name, argument } = expression.view()
        && name.name() == "log"
        && let ExprView::Function {
            name,
            argument: inner,
        } = argument.view()
        && name.name() == "abs"
    {
        Some(inner)
    } else {
        None
    }
}

fn has_log_abs_step(steps: &[DifferentiationStep]) -> bool {
    steps
        .iter()
        .any(|step| log_abs_inner(&step.before).is_some())
}

fn trusted_real_source(source: &DomainExpression, domain: ScalarDomain) -> bool {
    domain == ScalarDomain::Real
        && source.construction_domain() == Some(ScalarDomain::Real)
        && !source.has_external_history()
}

fn positive_power(exponent: &Expr) -> Result<usize, SymbolicDifferentiationError> {
    let ExprView::Integer(value) = exponent.view() else {
        return Err(SymbolicDifferentiationError::UnsupportedPower);
    };
    if value <= &Integer::zero() {
        return Err(SymbolicDifferentiationError::UnsupportedPower);
    }
    value
        .to_string()
        .parse::<usize>()
        .map_err(|_| SymbolicDifferentiationError::UnsupportedPower)
}

fn produce(
    original: &Expr,
    selected: &Symbol,
    power_limit: usize,
    domain: Option<ScalarDomain>,
    meter: &mut WorkBudget,
    steps: &mut Vec<DifferentiationStep>,
    check: &mut impl FnMut(&Expr) -> Result<(), EvaluationError>,
) -> Result<Expr, EvaluationError> {
    meter.charge(1)?;
    let (rule, derivative) = match original.view() {
        ExprView::Integer(_) | ExprView::Rational(_) => (DerivativeRuleId::Constant, Expr::from(0)),
        ExprView::Symbol(name) if name == selected => {
            (DerivativeRuleId::SelectedSymbol, Expr::from(1))
        }
        ExprView::Symbol(_) => (DerivativeRuleId::OtherSymbol, Expr::from(0)),
        ExprView::Function { name, argument } => {
            match name.name() {
                "sin" | "cos" | "exp" => {}
                "tan" if matches!(domain, Some(ScalarDomain::Real | ScalarDomain::Complex)) => {}
                "log" if domain == Some(ScalarDomain::Real) => {}
                _ => return Err(SymbolicDifferentiationError::UnsupportedFunction.into()),
            }
            let inner_argument = log_abs_inner(original).unwrap_or(argument);
            if log_abs_inner(original).is_some() && inner_argument == &Expr::from(0) {
                return Err(SymbolicDifferentiationError::MissingDomainCondition.into());
            }
            let inner = produce(
                inner_argument,
                selected,
                power_limit,
                domain,
                meter,
                steps,
                check,
            )?;
            meter.charge(4)?;
            match name.name() {
                "sin" => (
                    DerivativeRuleId::SineChain,
                    Expr::mul([Expr::cos(argument.clone()), inner]),
                ),
                "cos" => (
                    DerivativeRuleId::CosineChain,
                    Expr::mul([Expr::from(-1), Expr::sin(argument.clone()), inner]),
                ),
                "tan" => (
                    DerivativeRuleId::TangentChain,
                    Expr::mul([
                        Expr::pow(Expr::cos(argument.clone()), Expr::from(-2)),
                        inner,
                    ]),
                ),
                "exp" => (
                    DerivativeRuleId::ExponentialChain,
                    Expr::mul([Expr::exp(argument.clone()), inner]),
                ),
                "log" => (
                    DerivativeRuleId::LogarithmChain,
                    Expr::mul([Expr::pow(inner_argument.clone(), Expr::from(-1)), inner]),
                ),
                _ => return Err(SymbolicDifferentiationError::UnsupportedFunction.into()),
            }
        }
        ExprView::Add(terms) => {
            let mut derivatives = Vec::with_capacity(terms.len());
            for term in terms {
                derivatives.push(produce(
                    term,
                    selected,
                    power_limit,
                    domain,
                    meter,
                    steps,
                    check,
                )?);
            }
            meter.charge(terms.len() as u64)?;
            (DerivativeRuleId::Sum, Expr::add(derivatives))
        }
        ExprView::Mul(factors) => {
            // A flat n-factor product rule has O(n^2) structural work.
            let n = factors.len() as u64;
            meter.charge(n.saturating_mul(n))?;
            let mut derivatives = Vec::with_capacity(factors.len());
            for factor in factors {
                derivatives.push(produce(
                    factor,
                    selected,
                    power_limit,
                    domain,
                    meter,
                    steps,
                    check,
                )?);
            }
            let terms = factors.iter().enumerate().map(|(index, _)| {
                Expr::mul(factors.iter().enumerate().map(|(other, factor)| {
                    if index == other {
                        derivatives[index].clone()
                    } else {
                        factor.clone()
                    }
                }))
            });
            (DerivativeRuleId::Product, Expr::add(terms))
        }
        ExprView::Pow { base, exponent } => {
            // Reject powers exceeding the budget *before* converting the
            // arbitrary-precision exponent into machine-sized usize.
            if let ExprView::Integer(value) = exponent.view()
                && value > &Integer::from(power_limit)
            {
                return Err(EvaluationError::Limit(ResourceLimitKind::SymbolicPower));
            }
            let power = positive_power(exponent)?;
            let inner = produce(base, selected, power_limit, domain, meter, steps, check)?;
            meter.charge(3)?;
            let reduced = if power == 1 {
                Expr::from(1)
            } else {
                Expr::pow(base.clone(), Expr::from(power - 1))
            };
            (
                DerivativeRuleId::PositiveIntegerPower,
                Expr::mul([Expr::from(power), reduced, inner]),
            )
        }
    };
    check(&derivative)?;
    steps.push(DifferentiationStep {
        before: original.clone(),
        derivative: derivative.clone(),
        rule,
        relation: Relation::DerivativeOf,
    });
    Ok(derivative)
}

/// Generates typed, deterministic postorder derivative steps with a work meter.
pub(crate) fn generate_symbolic_derivative(
    original: &Expr,
    variable: &Symbol,
    power_limit: usize,
    meter: &mut WorkBudget,
    mut check: impl FnMut(&Expr) -> Result<(), EvaluationError>,
    source: Option<(&DomainExpression, ScalarDomain)>,
) -> Result<SymbolicDerivative, EvaluationError> {
    let mut steps = Vec::new();
    let derivative = produce(
        original,
        variable,
        power_limit,
        source.map(|(_, domain)| domain),
        meter,
        &mut steps,
        &mut check,
    )?;
    if has_log_abs_step(&steps) {
        let Some((source, domain)) = source else {
            return Err(SymbolicDifferentiationError::MissingDomainCondition.into());
        };
        if !trusted_real_source(source, domain) {
            return Err(SymbolicDifferentiationError::MissingDomainCondition.into());
        }
        for condition in source.conditions() {
            meter.charge(1)?;
            check(condition.expression())?;
        }
    }
    Ok(SymbolicDerivative {
        original: original.clone(),
        variable: variable.clone(),
        derivative,
        steps,
        source: source.map(|(source, _)| source.clone()),
        domain: source.map(|(_, domain)| domain),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerivativeVerificationError {
    MissingStep,
    UnexpectedStep,
    IncorrectRule,
    IncorrectDerivative,
    UnsupportedPower,
    UnsupportedFunction,
    MissingDomainCondition,
    DepthLimit,
}

impl fmt::Display for DerivativeVerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::MissingStep => "missing derivative step",
            Self::UnexpectedStep => "unexpected derivative step or source",
            Self::IncorrectRule => "wrong differentiation rule or relation",
            Self::IncorrectDerivative => "claimed derivative is not justified",
            Self::UnsupportedPower => "unsupported derivative power in claimed proof",
            Self::UnsupportedFunction => "unsupported analytic function in claimed proof",
            Self::MissingDomainCondition => "missing or mismatched analytic domain evidence",
            Self::DepthLimit => "derivative verification nesting limit exceeded",
        };
        f.write_str(message)
    }
}
impl Error for DerivativeVerificationError {}

/// Independent rule-specific reconstruction; does not call the generator.
///
/// Verifies each subtree in postorder, checks the relation and rule ID, and
/// requires all reported steps to be consumed exactly once. Every result is
/// built from the original children and independently verified derivatives.
fn verify_node<'a>(
    expr: &Expr,
    variable: &Symbol,
    steps: &mut impl Iterator<Item = &'a DifferentiationStep>,
    depth: usize,
    domain: Option<ScalarDomain>,
) -> Result<Expr, DerivativeVerificationError> {
    use DerivativeVerificationError as E;

    if depth > 256 {
        return Err(E::DepthLimit);
    }
    let (rule, expected) = match expr.view() {
        ExprView::Integer(_) | ExprView::Rational(_) => (DerivativeRuleId::Constant, Expr::from(0)),
        ExprView::Symbol(name) if name == variable => {
            (DerivativeRuleId::SelectedSymbol, Expr::from(1))
        }
        ExprView::Symbol(_) => (DerivativeRuleId::OtherSymbol, Expr::from(0)),
        ExprView::Function { name, argument } => {
            match name.name() {
                "sin" | "cos" | "exp" => {}
                "tan" if matches!(domain, Some(ScalarDomain::Real | ScalarDomain::Complex)) => {}
                "log" if domain == Some(ScalarDomain::Real) => {}
                _ => return Err(E::UnsupportedFunction),
            }
            let inner_argument = match argument.view() {
                ExprView::Function {
                    name: inner_name,
                    argument: inner,
                } if name.name() == "log" && inner_name.name() == "abs" => {
                    if inner == &Expr::from(0) {
                        return Err(E::MissingDomainCondition);
                    }
                    inner
                }
                _ => argument,
            };
            let inner = verify_node(inner_argument, variable, steps, depth + 1, domain)?;
            match name.name() {
                "sin" => (
                    DerivativeRuleId::SineChain,
                    Expr::mul([Expr::cos(argument.clone()), inner]),
                ),
                "cos" => (
                    DerivativeRuleId::CosineChain,
                    Expr::mul([Expr::from(-1), Expr::sin(argument.clone()), inner]),
                ),
                "tan" => (
                    DerivativeRuleId::TangentChain,
                    Expr::mul([
                        Expr::pow(Expr::cos(argument.clone()), Expr::from(-2)),
                        inner,
                    ]),
                ),
                "exp" => (
                    DerivativeRuleId::ExponentialChain,
                    Expr::mul([Expr::exp(argument.clone()), inner]),
                ),
                "log" => (
                    DerivativeRuleId::LogarithmChain,
                    Expr::mul([Expr::pow(inner_argument.clone(), Expr::from(-1)), inner]),
                ),
                _ => return Err(E::UnsupportedFunction),
            }
        }
        ExprView::Add(terms) => {
            let mut expected_terms = Vec::with_capacity(terms.len());
            for term in terms {
                expected_terms.push(verify_node(term, variable, steps, depth + 1, domain)?);
            }
            (DerivativeRuleId::Sum, Expr::add(expected_terms))
        }
        ExprView::Mul(factors) => {
            let mut gradients = Vec::with_capacity(factors.len());
            for factor in factors {
                gradients.push(verify_node(factor, variable, steps, depth + 1, domain)?);
            }
            let mut sum = Vec::with_capacity(factors.len());
            for i in 0..factors.len() {
                let mut term = Vec::with_capacity(factors.len());
                for (j, factor) in factors.iter().enumerate() {
                    term.push(if i == j {
                        gradients[j].clone()
                    } else {
                        factor.clone()
                    });
                }
                sum.push(Expr::mul(term));
            }
            (DerivativeRuleId::Product, Expr::add(sum))
        }
        ExprView::Pow { base, exponent } => {
            let exponent = positive_power(exponent).map_err(|_| E::UnsupportedPower)?;
            let derivative = verify_node(base, variable, steps, depth + 1, domain)?;
            let power = if exponent == 1 {
                Expr::from(1)
            } else {
                Expr::pow(base.clone(), Expr::from(exponent - 1))
            };
            (
                DerivativeRuleId::PositiveIntegerPower,
                Expr::mul([Expr::from(exponent), power, derivative]),
            )
        }
    };
    let step = steps.next().ok_or(E::MissingStep)?;
    if step.before != *expr {
        return Err(E::UnexpectedStep);
    }
    if step.relation != Relation::DerivativeOf || step.rule != rule {
        return Err(E::IncorrectRule);
    }
    if step.derivative != expected {
        return Err(E::IncorrectDerivative);
    }
    Ok(expected)
}

/// Independent exact rule verification; never compares sampled float values.
pub fn verify_symbolic_derivative(
    result: &SymbolicDerivative,
) -> Result<(), DerivativeVerificationError> {
    use DerivativeVerificationError as E;

    if result.steps.len() > 100_000 {
        return Err(E::UnexpectedStep);
    }
    match (&result.source, result.domain) {
        (None, None) => {}
        (Some(source), Some(domain)) => {
            if source.expression() != &result.original
                || (has_log_abs_step(&result.steps) && !trusted_real_source(source, domain))
            {
                return Err(E::MissingDomainCondition);
            }
            let required = definedness_obligations_in_domain(&result.original, 100_000, domain)
                .map_err(|_| E::MissingDomainCondition)?;
            if required
                .iter()
                .any(|condition| !source.conditions().contains(condition))
            {
                return Err(E::MissingDomainCondition);
            }
        }
        _ => return Err(E::MissingDomainCondition),
    }
    let mut steps = result.steps.iter();
    let verified = verify_node(
        &result.original,
        &result.variable,
        &mut steps,
        1,
        result.domain,
    )?;
    if steps.next().is_some() {
        return Err(E::UnexpectedStep);
    }
    if verified != result.derivative {
        return Err(E::IncorrectDerivative);
    }
    Ok(())
}

#[cfg(test)]
mod adversarial {
    use super::*;
    use crate::EvaluationContext;

    fn example() -> SymbolicDerivative {
        let x = Symbol::new("x").unwrap();
        let y = Expr::from(Symbol::new("y").unwrap());
        let expr = Expr::mul([Expr::from(x.clone()), y]);
        EvaluationContext::default()
            .differentiate_expression(&expr, &x)
            .unwrap()
    }

    #[test]
    fn rejects_forged_derivative_and_wrong_rule() {
        let mut claimed = example();
        claimed.derivative = Expr::from(99);
        assert_eq!(
            verify_symbolic_derivative(&claimed),
            Err(DerivativeVerificationError::IncorrectDerivative)
        );
        let mut claimed = example();
        claimed.steps[0].rule = DerivativeRuleId::Constant;
        assert_eq!(
            verify_symbolic_derivative(&claimed),
            Err(DerivativeVerificationError::IncorrectRule)
        );
    }

    #[test]
    fn rejects_wrong_relation_disconnected_and_extra_steps() {
        let mut claimed = example();
        claimed.steps[0].relation = Relation::Equal;
        assert_eq!(
            verify_symbolic_derivative(&claimed),
            Err(DerivativeVerificationError::IncorrectRule)
        );

        let mut claimed = example();
        claimed.steps.swap(0, 1);
        assert_eq!(
            verify_symbolic_derivative(&claimed),
            Err(DerivativeVerificationError::UnexpectedStep)
        );

        let mut claimed = example();
        let extra = claimed.steps[0].clone();
        claimed.steps.push(extra);
        assert_eq!(
            verify_symbolic_derivative(&claimed),
            Err(DerivativeVerificationError::UnexpectedStep)
        );

        let mut claimed = example();
        claimed.steps.pop();
        assert_eq!(
            verify_symbolic_derivative(&claimed),
            Err(DerivativeVerificationError::MissingStep)
        );
    }
}

#[cfg(test)]
mod analytic_adversarial {
    use super::*;
    use crate::EvaluationContext;

    #[test]
    fn forged_domain_and_function_rule_do_not_verify() {
        let symbol = Symbol::new("x").unwrap();
        let original = Expr::log(Expr::from(symbol.clone()));
        let real_source =
            DomainExpression::from_expr_in_domain(original.clone(), ScalarDomain::Real, 64, 8)
                .unwrap();
        let valid = EvaluationContext::default()
            .differentiate_domain_expression(&real_source, &symbol, ScalarDomain::Real)
            .unwrap();
        assert_eq!(verify_symbolic_derivative(&valid), Ok(()));

        let mut changed = valid.clone();
        changed.steps.last_mut().unwrap().rule = DerivativeRuleId::Constant;
        assert_eq!(
            verify_symbolic_derivative(&changed),
            Err(DerivativeVerificationError::IncorrectRule)
        );

        let mut changed = valid.clone();
        changed.domain = Some(ScalarDomain::Complex);
        assert_eq!(
            verify_symbolic_derivative(&changed),
            Err(DerivativeVerificationError::MissingDomainCondition)
        );

        let mut changed = valid.clone();
        changed.source = Some(
            DomainExpression::from_expr_in_domain(original, ScalarDomain::Complex, 64, 8).unwrap(),
        );
        assert_eq!(
            verify_symbolic_derivative(&changed),
            Err(DerivativeVerificationError::MissingDomainCondition)
        );
    }
}

#[cfg(test)]
mod log_abs_tests {
    use super::*;
    use crate::EvaluationContext;

    fn x() -> Symbol {
        Symbol::new("x").unwrap()
    }

    fn real(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(expression, ScalarDomain::Real, 128, 16).unwrap()
    }

    fn log_abs(argument: DomainExpression) -> DomainExpression {
        let absolute = DomainExpression::function(
            Symbol::new("abs").unwrap(),
            argument,
            ScalarDomain::Real,
            16,
        )
        .unwrap();
        DomainExpression::function(
            Symbol::new("log").unwrap(),
            absolute,
            ScalarDomain::Real,
            16,
        )
        .unwrap()
    }

    #[test]
    fn logarithm_of_absolute_value_has_checked_inner_derivative() {
        let variable = x();
        let x_expr = Expr::from(variable.clone());
        let context = EvaluationContext::default();
        let source = log_abs(real(x_expr.clone()));
        let proof = context
            .differentiate_domain_expression(&source, &variable, ScalarDomain::Real)
            .unwrap();
        assert_eq!(
            proof.derivative(),
            &Expr::pow(x_expr.clone(), Expr::from(-1))
        );
        assert_eq!(proof.conditions(), &[Condition::NonZero(x_expr.clone())]);
        assert_eq!(proof.steps().len(), 2);
        assert_eq!(proof.steps()[0].before(), &x_expr);
        assert_eq!(proof.steps()[1].rule(), DerivativeRuleId::LogarithmChain);
        assert_eq!(
            proof.verify_against_source(&source, &variable, ScalarDomain::Real),
            Ok(())
        );

        let inner = Expr::add([Expr::pow(x_expr.clone(), Expr::from(2)), Expr::from(-1)]);
        let source = log_abs(real(inner.clone()));
        let proof = context
            .differentiate_domain_expression(&source, &variable, ScalarDomain::Real)
            .unwrap();
        assert_eq!(
            proof.derivative(),
            &Expr::mul([
                Expr::from(2),
                x_expr,
                Expr::pow(inner.clone(), Expr::from(-1))
            ])
        );
        assert_eq!(proof.conditions(), &[Condition::NonZero(inner)]);
        assert_eq!(verify_symbolic_derivative(&proof), Ok(()));
    }

    #[test]
    fn retains_erased_source_holes_and_rejects_forged_source() {
        let variable = x();
        let x_expr = Expr::from(variable.clone());
        let hole = Expr::add([x_expr.clone(), Expr::from(-1)]);
        let erased = real(Expr::from(0)).divide(real(hole.clone()), 16).unwrap();
        let argument = DomainExpression::add([erased, real(x_expr.clone())], 16).unwrap();
        let source = log_abs(argument);
        let context = EvaluationContext::default();
        let proof = context
            .differentiate_domain_expression(&source, &variable, ScalarDomain::Real)
            .unwrap();
        assert_eq!(
            proof.derivative(),
            &Expr::pow(x_expr.clone(), Expr::from(-1))
        );
        assert!(
            proof
                .conditions()
                .contains(&Condition::NonZero(hole.clone()))
        );
        assert!(proof.conditions().contains(&Condition::NonZero(x_expr)));
        assert_eq!(
            proof.verify_against_source(&source, &variable, ScalarDomain::Real),
            Ok(())
        );
        let mut forged = proof.clone();
        forged.source = Some(real(source.expression().clone()));
        assert_eq!(
            forged.verify_against_source(&source, &variable, ScalarDomain::Real),
            Err(DerivativeVerificationError::UnexpectedStep)
        );

        let external =
            DomainExpression::with_conditions(Expr::from(0), [Condition::NonZero(hole)], 128, 16)
                .unwrap();
        let external = DomainExpression::add([external, source], 16).unwrap();
        assert!(
            context
                .differentiate_domain_expression(&external, &variable, ScalarDomain::Real)
                .is_err()
        );
        forged.source = Some(external);
        assert_eq!(
            verify_symbolic_derivative(&forged),
            Err(DerivativeVerificationError::MissingDomainCondition)
        );
    }

    #[test]
    fn logarithmic_rule_is_checked_and_unsupported_inputs_are_refused() {
        let variable = x();
        let x_expr = Expr::from(variable.clone());
        let context = EvaluationContext::default();
        let source = log_abs(real(x_expr.clone()));
        let proof = context
            .differentiate_domain_expression(&source, &variable, ScalarDomain::Real)
            .unwrap();
        let mut forged = proof.clone();
        forged.steps.last_mut().unwrap().derivative = Expr::from(7);
        forged.derivative = Expr::from(7);
        assert_eq!(
            verify_symbolic_derivative(&forged),
            Err(DerivativeVerificationError::IncorrectDerivative)
        );
        let mut forged = proof;
        forged.steps.remove(0);
        assert_eq!(
            verify_symbolic_derivative(&forged),
            Err(DerivativeVerificationError::UnexpectedStep)
        );

        assert!(
            context
                .differentiate_expression(source.expression(), &variable)
                .is_err()
        );
        assert!(
            context
                .differentiate_domain_expression(&source, &variable, ScalarDomain::Complex)
                .is_err()
        );
        for unsupported in [
            real(Expr::abs(x_expr.clone())),
            log_abs(real(Expr::from(0))),
            log_abs(real(Expr::abs(x_expr.clone()))),
            log_abs(real(Expr::pow(x_expr, Expr::from(-1)))),
        ] {
            assert!(
                context
                    .differentiate_domain_expression(&unsupported, &variable, ScalarDomain::Real)
                    .is_err()
            );
        }
    }
}
