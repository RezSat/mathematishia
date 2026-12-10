//! Exact percentage, projective ratio and quotient proportion operations.

use mathema::{Integer, Rational};

use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElementaryOperation {
    PercentOf {
        percent: Rational,
        base: Rational,
    },
    PercentChange {
        old: Rational,
        new: Rational,
    },
    ApplyChange {
        base: Rational,
        percent: Rational,
    },
    ReverseChange {
        changed: Rational,
        percent: Rational,
    },
    PercentPointDifference {
        from: Rational,
        to: Rational,
    },
    Ratio {
        first: Rational,
        second: Rational,
    },
    /// a:b = c:d, exactly one absent entry; both denominators must be nonzero.
    Proportion([Option<Rational>; 4]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElementaryResult {
    Value(Rational),
    Ratio { first: Integer, second: Integer },
    Unique(Rational),
    AllRationals,
    AllNonzeroRationals,
    Empty,
    Undefined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementaryError {
    InvalidInput,
    UnsupportedNegativeBase,
    InvalidCertificate,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for ElementaryError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

fn constant(n: i32) -> Rational {
    Rational::from(Integer::from(n))
}

fn zero(value: &Rational) -> bool {
    value.numerator().is_zero()
}

fn budget(ctx: &EvaluationContext) -> WorkBudget {
    let mut limits = ctx.limits();
    limits.max_work_units = limits.max_work_units.min(32);
    WorkBudget::new(limits)
}

fn admit(ctx: &EvaluationContext, operation: &ElementaryOperation) -> Result<(), ElementaryError> {
    use ElementaryOperation::*;
    match operation {
        PercentOf { percent, base } | ApplyChange { percent, base } => {
            ctx.check_rational(percent)?;
            ctx.check_rational(base)?;
        }
        PercentChange { old, new } => {
            ctx.check_rational(old)?;
            ctx.check_rational(new)?;
            if old.numerator() < &Integer::zero() {
                return Err(ElementaryError::UnsupportedNegativeBase);
            }
        }
        ReverseChange { changed, percent } => {
            ctx.check_rational(changed)?;
            ctx.check_rational(percent)?;
        }
        PercentPointDifference { from, to } => {
            ctx.check_rational(from)?;
            ctx.check_rational(to)?;
        }
        Ratio { first, second } => {
            ctx.check_rational(first)?;
            ctx.check_rational(second)?;
            if zero(first) && zero(second) {
                return Err(ElementaryError::InvalidInput);
            }
        }
        Proportion(entries) => {
            if entries.iter().filter(|entry| entry.is_none()).count() != 1
                || entries[1].as_ref().is_some_and(zero)
                || entries[3].as_ref().is_some_and(zero)
            {
                return Err(ElementaryError::InvalidInput);
            }
            for value in entries.iter().flatten() {
                ctx.check_rational(value)?;
            }
        }
    }
    Ok(())
}

fn admit_result(ctx: &EvaluationContext, result: &ElementaryResult) -> Result<(), EvaluationError> {
    match result {
        ElementaryResult::Value(value) | ElementaryResult::Unique(value) => {
            ctx.check_rational(value)
        }
        ElementaryResult::Ratio { first, second } => {
            if first.bit_len().max(second.bit_len()) > ctx.limits().max_scalar_bits {
                return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn linear_proportion(
    meter: &mut WorkBudget,
    entries: &[Option<Rational>; 4],
) -> Result<(Rational, Rational, bool), ElementaryError> {
    match entries {
        [None, Some(b), Some(c), Some(d)] => Ok((d.clone(), meter.multiply_scalar(b, c)?, false)),
        [Some(a), None, Some(c), Some(d)] => Ok((c.clone(), meter.multiply_scalar(a, d)?, true)),
        [Some(a), Some(b), None, Some(d)] => Ok((b.clone(), meter.multiply_scalar(a, d)?, false)),
        [Some(a), Some(b), Some(c), None] => Ok((a.clone(), meter.multiply_scalar(b, c)?, true)),
        _ => Err(ElementaryError::InvalidInput),
    }
}

fn solve_linear(
    meter: &mut WorkBudget,
    coefficient: &Rational,
    rhs: &Rational,
    nonzero: bool,
) -> Result<ElementaryResult, EvaluationError> {
    use ElementaryResult::*;
    if zero(coefficient) {
        return Ok(if !zero(rhs) {
            Empty
        } else if nonzero {
            AllNonzeroRationals
        } else {
            AllRationals
        });
    }
    let value = meter.quotient(rhs, coefficient)?;
    Ok(if nonzero && zero(&value) {
        Empty
    } else {
        Unique(value)
    })
}

fn verify_linear(
    meter: &mut WorkBudget,
    coefficient: &Rational,
    rhs: &Rational,
    nonzero: bool,
    result: &ElementaryResult,
) -> Result<bool, EvaluationError> {
    use ElementaryResult::*;
    if zero(coefficient) {
        return Ok(if !zero(rhs) {
            matches!(result, Empty)
        } else if nonzero {
            matches!(result, AllNonzeroRationals)
        } else {
            matches!(result, AllRationals)
        });
    }
    if nonzero && zero(rhs) {
        return Ok(matches!(result, Empty));
    }
    match result {
        Unique(value) if !nonzero || !zero(value) => {
            Ok(meter.multiply_scalar(coefficient, value)? == *rhs)
        }
        _ => Ok(false),
    }
}

pub fn evaluate_elementary(
    ctx: &EvaluationContext,
    operation: &ElementaryOperation,
) -> Result<ElementaryResult, ElementaryError> {
    admit(ctx, operation)?;
    let mut meter = budget(ctx);
    meter.charge(1)?;
    let hundred = constant(100);
    use ElementaryOperation::*;
    let result = match operation {
        PercentOf { percent, base } => {
            let product = meter.multiply_scalar(percent, base)?;
            ElementaryResult::Value(meter.quotient(&product, &hundred)?)
        }
        PercentChange { old, new } => {
            if zero(old) {
                ElementaryResult::Undefined
            } else {
                let delta = meter.subtract_scalar(new, old)?;
                let scaled = meter.multiply_scalar(&hundred, &delta)?;
                ElementaryResult::Value(meter.quotient(&scaled, old)?)
            }
        }
        ApplyChange { base, percent } => {
            let scaled = meter.add_scalar(&hundred, percent)?;
            let product = meter.multiply_scalar(base, &scaled)?;
            ElementaryResult::Value(meter.quotient(&product, &hundred)?)
        }
        ReverseChange { changed, percent } => {
            let coefficient = meter.add_scalar(&hundred, percent)?;
            let rhs = meter.multiply_scalar(&hundred, changed)?;
            solve_linear(&mut meter, &coefficient, &rhs, false)?
        }
        PercentPointDifference { from, to } => {
            ElementaryResult::Value(meter.subtract_scalar(to, from)?)
        }
        Ratio { first, second } => {
            if zero(second) {
                ElementaryResult::Ratio {
                    first: Integer::one(),
                    second: Integer::zero(),
                }
            } else {
                // Canonical Q quotient has exactly the primitive integer pair
                // obtained by clearing denominators and removing the gcd.
                let ratio = meter.quotient(first, second)?;
                ElementaryResult::Ratio {
                    first: ratio.numerator().clone(),
                    second: ratio.denominator().clone(),
                }
            }
        }
        Proportion(entries) => {
            let (coefficient, rhs, nonzero) = linear_proportion(&mut meter, entries)?;
            solve_linear(&mut meter, &coefficient, &rhs, nonzero)?
        }
    };
    admit_result(ctx, &result)?;
    verify_with_budget(operation, &result, &mut meter)?;
    Ok(result)
}

pub fn verify_elementary(
    ctx: &EvaluationContext,
    operation: &ElementaryOperation,
    result: &ElementaryResult,
) -> Result<(), ElementaryError> {
    admit(ctx, operation)?;
    admit_result(ctx, result)?;
    verify_with_budget(operation, result, &mut budget(ctx))
}

fn verify_ratio(
    meter: &mut WorkBudget,
    a: &Rational,
    b: &Rational,
    result: &ElementaryResult,
) -> Result<bool, EvaluationError> {
    let ElementaryResult::Ratio { first, second } = result else {
        return Ok(false);
    };
    if zero(b) {
        return Ok(first.is_one() && second.is_zero());
    }
    if second <= &Integer::zero() {
        return Ok(false);
    }
    // Cross multiplication checks the claimed pair against the original
    // rational operands. A separate gcd check enforces primitive form.
    let left = meter.multiply_scalar(&Rational::from(first.clone()), b)?;
    let right = meter.multiply_scalar(&Rational::from(second.clone()), a)?;
    meter.charge(1)?;
    Ok(left == right && first.gcd(second).is_one())
}

fn verify_with_budget(
    operation: &ElementaryOperation,
    result: &ElementaryResult,
    meter: &mut WorkBudget,
) -> Result<(), ElementaryError> {
    use ElementaryOperation::*;
    use ElementaryResult::Value;
    meter.charge(1)?;
    let hundred = constant(100);
    let valid = match (operation, result) {
        (PercentOf { percent, base }, Value(value)) => {
            let lhs = meter.multiply_scalar(&hundred, value)?;
            lhs == meter.multiply_scalar(percent, base)?
        }
        (PercentChange { old, .. }, ElementaryResult::Undefined) => zero(old),
        (PercentChange { old, new }, Value(value)) if !zero(old) => {
            let lhs = meter.multiply_scalar(old, value)?;
            let delta = meter.subtract_scalar(new, old)?;
            lhs == meter.multiply_scalar(&hundred, &delta)?
        }
        (ApplyChange { base, percent }, Value(value)) => {
            let lhs = meter.multiply_scalar(&hundred, value)?;
            let scaled = meter.add_scalar(&hundred, percent)?;
            lhs == meter.multiply_scalar(base, &scaled)?
        }
        (ReverseChange { changed, percent }, _) => {
            let coefficient = meter.add_scalar(&hundred, percent)?;
            let rhs = meter.multiply_scalar(&hundred, changed)?;
            verify_linear(meter, &coefficient, &rhs, false, result)?
        }
        (PercentPointDifference { from, to }, Value(value)) => {
            meter.add_scalar(from, value)? == *to
        }
        (Ratio { first, second }, _) => verify_ratio(meter, first, second, result)?,
        (Proportion(entries), _) => {
            let (coefficient, rhs, nonzero) = linear_proportion(meter, entries)?;
            verify_linear(meter, &coefficient, &rhs, nonzero, result)?
        }
        _ => false,
    };
    if !valid {
        return Err(ElementaryError::InvalidCertificate);
    }
    Ok(())
}
