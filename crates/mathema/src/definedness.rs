//! Definedness conditions for the integer-power scalar expression domain.

use std::error::Error;
use std::fmt;

use crate::{Condition, Expr, ExprView, Integer, Rational, ScalarDomain, Symbol};

/// Errors are distinct from an unmet or contradicted nonzero condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinednessError {
    UnsupportedExponent,
    UnsupportedFunction,
    ZeroDenominator,
    NodeLimitExceeded,
    ConditionLimitExceeded,
    DomainMismatch {
        left: ScalarDomain,
        right: ScalarDomain,
    },
}

impl fmt::Display for DefinednessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedExponent => {
                f.write_str("definedness is unsupported for this exponent")
            }
            Self::UnsupportedFunction => f.write_str("function definedness is unsupported"),
            Self::ZeroDenominator => f.write_str("division by zero"),
            Self::NodeLimitExceeded => {
                f.write_str("definedness inspection exceeded the node limit")
            }
            Self::ConditionLimitExceeded => f.write_str("definedness condition limit exceeded"),
            Self::DomainMismatch { left, right } => {
                write!(
                    f,
                    "incompatible construction domains: {left:?} and {right:?}"
                )
            }
        }
    }
}

impl Error for DefinednessError {}

/// A normalized expression together with the domain restrictions of its
/// construction history.
///
/// Unlike Expr alone, this type keeps restrictions when normalizing a product
/// removes an undefined factor, as in 0 * x^-1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainExpression {
    expression: Expr,
    conditions: Vec<Condition>,
    construction_domain: Option<ScalarDomain>,
    external_history: bool,
}

impl DomainExpression {
    pub fn from_expr(expression: Expr, max_nodes: usize) -> Result<Self, DefinednessError> {
        let conditions = definedness_obligations(&expression, max_nodes)?;
        Ok(Self {
            expression,
            conditions,
            construction_domain: None,
            external_history: false,
        })
    }

    /// Inspects built-in functions and integer powers in an explicitly
    /// selected scalar domain. Unlike from_expr, function calls are admitted.
    pub fn from_expr_in_domain(
        expression: Expr,
        domain: ScalarDomain,
        max_nodes: usize,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        let conditions = definedness_obligations_in_domain(&expression, max_nodes, domain)?;
        if conditions.len() > max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        Ok(Self {
            expression,
            conditions,
            construction_domain: Some(domain),
            external_history: false,
        })
    }

    /// Applies a supported unary function while preserving all restrictions
    /// inherited from its argument, even if later simplification removes it.
    pub fn function(
        name: Symbol,
        argument: Self,
        domain: ScalarDomain,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        argument.check_construction_domain(domain)?;
        let external_history = argument.external_history;
        let expression = Expr::function(name, argument.expression);
        let direct = expression
            .function_domain_conditions(domain)
            .ok_or(DefinednessError::UnsupportedFunction)?;
        let mut conditions = argument.conditions;
        if conditions.len() > max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        for condition in direct {
            append_unique(&mut conditions, condition, max_conditions)?;
        }
        Ok(Self {
            expression,
            conditions,
            construction_domain: Some(domain),
            external_history,
        })
    }

    /// Constructs an expression with additional restrictions from an earlier
    /// transformation or its source expression. These externally supplied
    /// restrictions do not establish a construction domain or prove equivalence.
    pub fn with_conditions(
        expression: Expr,
        inherited: impl IntoIterator<Item = Condition>,
        max_nodes: usize,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        let mut conditions = Vec::new();
        for condition in inherited {
            append_unique(&mut conditions, condition, max_conditions)?;
        }
        let external_history = !conditions.is_empty();
        for condition in definedness_obligations(&expression, max_nodes)? {
            append_unique(&mut conditions, condition, max_conditions)?;
        }
        Ok(Self {
            expression,
            conditions,
            construction_domain: None,
            external_history,
        })
    }

    pub fn expression(&self) -> &Expr {
        &self.expression
    }

    pub fn conditions(&self) -> &[Condition] {
        &self.conditions
    }

    /// The explicitly selected domain, if one was supplied during construction.
    /// Legacy algebraic values and externally supplied history are unbound.
    pub fn construction_domain(&self) -> Option<ScalarDomain> {
        self.construction_domain
    }

    /// Whether any restrictions were supplied externally rather than collected
    /// by construction. Binding or rebuilding a value cannot certify that history.
    pub fn has_external_history(&self) -> bool {
        self.external_history
    }

    /// Rejects reinterpretation of a bound value. Acceptance of an unbound
    /// value does not certify its origin or the truth of its conditions.
    pub fn check_construction_domain(&self, domain: ScalarDomain) -> Result<(), DefinednessError> {
        merge_domains(self.construction_domain, Some(domain)).map(|_| ())
    }

    /// Retains the source's domain and restrictions and collects those of the
    /// replacement expression. The caller must separately verify equivalence.
    pub fn rebuild_with_expression(
        &self,
        expression: Expr,
        max_nodes: usize,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        if self.conditions.len() > max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        let direct = match self.construction_domain {
            Some(domain) => definedness_obligations_in_domain(&expression, max_nodes, domain),
            None => definedness_obligations(&expression, max_nodes),
        }?;
        let mut conditions = self.conditions.clone();
        for condition in direct {
            append_unique(&mut conditions, condition, max_conditions)?;
        }
        Ok(Self {
            expression,
            conditions,
            construction_domain: self.construction_domain,
            external_history: self.external_history,
        })
    }

    /// Substitutes into both the normalized value and its retained restrictions.
    /// A used replacement contributes its own restrictions. When both operands
    /// have trusted history in the same construction domain, the internally
    /// derived restrictions retain that provenance.
    pub fn substitute(
        &self,
        symbol: &Symbol,
        replacement: &Self,
        max_nodes: usize,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        let mut encountered = occurrence(&self.expression, symbol, max_nodes)?;
        if !encountered {
            for condition in &self.conditions {
                if occurrence(condition.expression(), symbol, max_nodes)? {
                    encountered = true;
                    break;
                }
            }
        }
        if !encountered {
            return self.rebuild_with_expression(
                self.expression.clone(),
                max_nodes,
                max_conditions,
            );
        }

        let domain = merge_domains(self.construction_domain, replacement.construction_domain)?;
        let expression = self.expression.substitute(symbol, &replacement.expression);
        let conditions = self
            .conditions
            .iter()
            .map(|condition| substitute_condition(condition, symbol, &replacement.expression))
            .chain(replacement.conditions.iter().cloned());

        let Some(domain) = domain else {
            return Self::with_conditions(expression, conditions, max_nodes, max_conditions);
        };
        let trusted = self.construction_domain == Some(domain)
            && replacement.construction_domain == Some(domain)
            && !self.external_history
            && !replacement.external_history;
        let value = Self::from_expr_in_domain(expression, domain, max_nodes, max_conditions)?;
        let mut history = Vec::new();
        for condition in conditions {
            append_unique(&mut history, condition, max_conditions)?;
        }
        let external_history = !trusted && !history.is_empty();
        if trusted {
            // A guard retained after normalization can still contain the
            // substituted symbol. Collect definedness of the new guard even
            // when it is no longer visible in the normalized value.
            for index in 0..history.len() {
                let direct = definedness_obligations_in_domain(
                    history[index].expression(),
                    max_nodes,
                    domain,
                )?;
                for condition in direct {
                    append_unique(&mut history, condition, max_conditions)?;
                }
            }
        }
        for condition in value.conditions {
            append_unique(&mut history, condition, max_conditions)?;
        }
        Ok(Self {
            expression: value.expression,
            conditions: history,
            construction_domain: Some(domain),
            external_history,
        })
    }

    pub fn add(
        parts: impl IntoIterator<Item = Self>,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        Self::combine(parts, max_conditions, true)
    }

    pub fn multiply(
        parts: impl IntoIterator<Item = Self>,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        Self::combine(parts, max_conditions, false)
    }

    fn combine(
        parts: impl IntoIterator<Item = Self>,
        max_conditions: usize,
        sum: bool,
    ) -> Result<Self, DefinednessError> {
        let mut expressions = Vec::new();
        let mut conditions = Vec::new();
        let mut construction_domain = None;
        let mut external_history = false;
        for part in parts {
            external_history |= part.external_history;
            construction_domain = merge_domains(construction_domain, part.construction_domain)?;
            for condition in part.conditions {
                append_unique(&mut conditions, condition, max_conditions)?;
            }
            expressions.push(part.expression);
        }
        Ok(Self {
            expression: if sum {
                Expr::add(expressions)
            } else {
                Expr::mul(expressions)
            },
            conditions,
            construction_domain,
            external_history,
        })
    }

    /// Divides expressions without discarding denominator exclusions.
    pub fn divide(self, divisor: Self, max_conditions: usize) -> Result<Self, DefinednessError> {
        let construction_domain =
            merge_domains(self.construction_domain, divisor.construction_domain)?;
        let external_history = self.external_history || divisor.external_history;
        let mut conditions = self.conditions;
        if conditions.len() > max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        for condition in divisor.conditions {
            append_unique(&mut conditions, condition, max_conditions)?;
        }
        let inverse = match divisor.expression.view() {
            ExprView::Integer(value) => {
                let scalar = Rational::from(value.clone());
                Expr::from(
                    Rational::new(scalar.denominator().clone(), scalar.numerator().clone())
                        .map_err(|_| DefinednessError::ZeroDenominator)?,
                )
            }
            ExprView::Rational(value) => Expr::from(
                Rational::new(value.denominator().clone(), value.numerator().clone())
                    .map_err(|_| DefinednessError::ZeroDenominator)?,
            ),
            _ => {
                append_unique(
                    &mut conditions,
                    Condition::NonZero(divisor.expression.clone()),
                    max_conditions,
                )?;
                Expr::pow(divisor.expression, Expr::from(-1))
            }
        };
        Ok(Self {
            expression: Expr::mul([self.expression, inverse]),
            conditions,
            construction_domain,
            external_history,
        })
    }

    /// Power with an explicitly evaluated integer exponent.
    pub fn pow(self, exponent: Self, max_conditions: usize) -> Result<Self, DefinednessError> {
        let construction_domain =
            merge_domains(self.construction_domain, exponent.construction_domain)?;
        let external_history = self.external_history || exponent.external_history;
        let ExprView::Integer(value) = exponent.expression.view() else {
            return Err(DefinednessError::UnsupportedExponent);
        };
        let nonpositive = value <= &Integer::zero();
        let mut conditions = self.conditions;
        for condition in exponent.conditions {
            append_unique(&mut conditions, condition, max_conditions)?;
        }
        if nonpositive {
            append_unique(
                &mut conditions,
                Condition::NonZero(self.expression.clone()),
                max_conditions,
            )?;
        }
        if conditions.len() > max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        Ok(Self {
            expression: Expr::pow(self.expression, exponent.expression),
            conditions,
            construction_domain,
            external_history,
        })
    }

    pub fn pow_integer(
        self,
        exponent: Integer,
        max_conditions: usize,
    ) -> Result<Self, DefinednessError> {
        let mut conditions = self.conditions;
        if exponent <= Integer::zero() {
            append_unique(
                &mut conditions,
                Condition::NonZero(self.expression.clone()),
                max_conditions,
            )?;
        }
        if conditions.len() > max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        Ok(Self {
            expression: Expr::pow(self.expression, Expr::from(exponent)),
            conditions,
            construction_domain: self.construction_domain,
            external_history: self.external_history,
        })
    }
}

fn substitute_condition(condition: &Condition, symbol: &Symbol, replacement: &Expr) -> Condition {
    let value = condition.expression().substitute(symbol, replacement);
    match condition {
        Condition::NonZero(_) => Condition::NonZero(value),
        Condition::Positive(_) => Condition::Positive(value),
        Condition::Real(_) => Condition::Real(value),
        Condition::Integer(_) => Condition::Integer(value),
        Condition::InDomain { domain, .. } => Condition::InDomain {
            expression: value,
            domain: *domain,
        },
    }
}

fn occurrence(expr: &Expr, symbol: &Symbol, max_nodes: usize) -> Result<bool, DefinednessError> {
    let mut pending = vec![expr];
    let mut visited = 0usize;
    while let Some(current) = pending.pop() {
        visited += 1;
        if visited > max_nodes {
            return Err(DefinednessError::NodeLimitExceeded);
        }
        match current.view() {
            ExprView::Symbol(found) if found == symbol => return Ok(true),
            ExprView::Add(children) | ExprView::Mul(children) => {
                pending.extend(children.iter());
            }
            ExprView::Pow { base, exponent } => {
                pending.push(base);
                pending.push(exponent);
            }
            ExprView::Function { argument, .. } => pending.push(argument),
            _ => {}
        }
    }
    Ok(false)
}

fn merge_domains(
    left: Option<ScalarDomain>,
    right: Option<ScalarDomain>,
) -> Result<Option<ScalarDomain>, DefinednessError> {
    match (left, right) {
        (Some(left), Some(right)) if left != right => {
            Err(DefinednessError::DomainMismatch { left, right })
        }
        _ => Ok(left.or(right)),
    }
}

fn append_unique(
    conditions: &mut Vec<Condition>,
    condition: Condition,
    max_conditions: usize,
) -> Result<(), DefinednessError> {
    if !conditions.contains(&condition) {
        if conditions.len() >= max_conditions {
            return Err(DefinednessError::ConditionLimitExceeded);
        }
        conditions.push(condition);
    }
    Ok(())
}

/// Finds the conditions required to evaluate an expression over the complex
/// scalars with integer powers. A negative or zero exponent requires its base
/// to be nonzero; this convention leaves 0^0 undefined.
///
/// Conditions are listed in left-to-right depth-first order without duplicates.
/// An empty list means no restrictions in the supported expression grammar.
/// This function inspects an already constructed Expr: conditions discarded by
/// earlier constructor normalization cannot be recovered here.
pub fn definedness_obligations(
    expression: &Expr,
    max_nodes: usize,
) -> Result<Vec<Condition>, DefinednessError> {
    collect_obligations(expression, max_nodes, None)
}

/// Collects supported built-in function and integer-power restrictions in the
/// requested real or complex domain, including nested function arguments.
/// This returns symbolic obligations, not proof that they hold.
pub fn definedness_obligations_in_domain(
    expression: &Expr,
    max_nodes: usize,
    domain: ScalarDomain,
) -> Result<Vec<Condition>, DefinednessError> {
    collect_obligations(expression, max_nodes, Some(domain))
}

fn collect_obligations(
    expression: &Expr,
    max_nodes: usize,
    domain: Option<ScalarDomain>,
) -> Result<Vec<Condition>, DefinednessError> {
    let mut pending = vec![expression];
    let mut conditions = Vec::new();
    let mut visited = 0usize;

    while let Some(expr) = pending.pop() {
        visited += 1;
        if visited > max_nodes {
            return Err(DefinednessError::NodeLimitExceeded);
        }
        match expr.view() {
            ExprView::Integer(_) | ExprView::Rational(_) | ExprView::Symbol(_) => {}
            ExprView::Add(children) | ExprView::Mul(children) => {
                if children.len()
                    > max_nodes
                        .saturating_sub(visited)
                        .saturating_sub(pending.len())
                {
                    return Err(DefinednessError::NodeLimitExceeded);
                }
                pending.extend(children.iter().rev());
            }
            ExprView::Function { argument, .. } => {
                let Some(domain) = domain else {
                    return Err(DefinednessError::UnsupportedFunction);
                };
                let direct = expr
                    .function_domain_conditions(domain)
                    .ok_or(DefinednessError::UnsupportedFunction)?;
                for condition in direct {
                    if !conditions.contains(&condition) {
                        conditions.push(condition);
                    }
                }
                pending.push(argument);
            }
            ExprView::Pow { base, exponent } => {
                let ExprView::Integer(n) = exponent.view() else {
                    return Err(DefinednessError::UnsupportedExponent);
                };
                if n <= &Integer::zero() {
                    let condition = Condition::NonZero(base.clone());
                    if !conditions.contains(&condition) {
                        conditions.push(condition);
                    }
                }
                pending.push(exponent);
                pending.push(base);
            }
        }
        if pending.len() > max_nodes - visited {
            return Err(DefinednessError::NodeLimitExceeded);
        }
    }

    Ok(conditions)
}
