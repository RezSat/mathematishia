//! Exact scalar division and bounded integer/rational nth-root certificates.

use std::cmp::Ordering;

use mathema::{Integer, Rational};

use crate::integer_congruence::Meter;
use crate::{
    CheckedRationalError, CheckedRationalOp, EvaluationContext, EvaluationError, ResourceLimitKind,
    checked_rational_arithmetic, verify_checked_rational_arithmetic,
};

pub fn checked_rational_division(
    ctx: &EvaluationContext,
    a: &Rational,
    b: &Rational,
) -> Result<Rational, CheckedRationalError> {
    checked_rational_arithmetic(ctx, a, b, CheckedRationalOp::Divide)
}

pub fn verify_checked_rational_division(
    ctx: &EvaluationContext,
    a: &Rational,
    b: &Rational,
    result: &Rational,
) -> Result<(), CheckedRationalError> {
    verify_checked_rational_arithmetic(ctx, a, b, CheckedRationalOp::Divide, result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactRootError {
    InvalidDegree,
    UndefinedEvenRoot,
    InvalidCertificate,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for ExactRootError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerNthRoot {
    /// floor(|n|^(1/k)); this is not the signed floor for negative n.
    pub magnitude_floor: Integer,
    /// Present exactly when the original signed radicand has an integer root.
    pub exact_value: Option<Integer>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RationalNthRoot {
    pub numerator_root: IntegerNthRoot,
    pub denominator_root: IntegerNthRoot,
    /// Present exactly when the rational has an exact rational root.
    pub value: Option<Rational>,
}

fn admit(ctx: &EvaluationContext, n: &Integer, k: u32) -> Result<(), ExactRootError> {
    if !(2..=64).contains(&k) {
        return Err(ExactRootError::InvalidDegree);
    }
    let limits = ctx.limits();
    if n.bit_len() > limits.max_scalar_bits.min(4096) {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    if n.bit_len() > limits.max_intermediate_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::IntermediateScalarBits).into());
    }
    if n < &Integer::zero() && k.is_multiple_of(2) {
        return Err(ExactRootError::UndefinedEvenRoot);
    }
    Ok(())
}

fn magnitude(n: &Integer) -> Integer {
    if n < &Integer::zero() { -n } else { n.clone() }
}

// Compare base^k with n without ever forming an integer larger than n
// (the conservative intermediate-size meter may still refuse a product).
fn power_cmp(
    meter: &mut Meter,
    base: &Integer,
    k: u32,
    n: &Integer,
) -> Result<Ordering, EvaluationError> {
    meter.charge(1)?;
    meter.size(base.bit_len())?;
    meter.size(n.bit_len())?;
    if base.is_zero() {
        return Ok(Integer::zero().cmp(n));
    }
    let threshold = meter.divide(n, base)?.0;
    let mut product = Integer::one();
    for _ in 0..k {
        if product > threshold {
            return Ok(Ordering::Greater);
        }
        product = meter.mul(&product, base)?;
    }
    Ok(product.cmp(n))
}

pub(crate) fn generate(
    meter: &mut Meter,
    n: &Integer,
    k: u32,
) -> Result<IntegerNthRoot, ExactRootError> {
    let abs = magnitude(n);
    let mut low = Integer::zero();
    let mut high = Integer::one();
    let two = Integer::from(2);
    for _ in 0..abs.bit_len().div_ceil(u64::from(k)) {
        high = meter.mul(&high, &two)?;
    }
    while meter.sub(&high, &low)? > Integer::one() {
        let sum = meter.add(&low, &high)?;
        let mid = meter.divide(&sum, &two)?.0;
        if power_cmp(meter, &mid, k, &abs)? == Ordering::Greater {
            high = mid;
        } else {
            low = mid;
        }
    }
    let exact_value = if power_cmp(meter, &low, k, &abs)? == Ordering::Equal {
        Some(if n < &Integer::zero() {
            -&low
        } else {
            low.clone()
        })
    } else {
        None
    };
    Ok(IntegerNthRoot {
        magnitude_floor: low,
        exact_value,
    })
}

fn verify_integer_with_meter(
    meter: &mut Meter,
    n: &Integer,
    k: u32,
    evidence: &IntegerNthRoot,
) -> Result<(), ExactRootError> {
    let invalid = ExactRootError::InvalidCertificate;
    let abs = magnitude(n);
    let floor = &evidence.magnitude_floor;
    meter.size(floor.bit_len())?;
    if floor < &Integer::zero() || floor > &abs {
        return Err(invalid);
    }
    let comparison = power_cmp(meter, floor, k, &abs)?;
    let next = meter.add(floor, &Integer::one())?;
    if comparison == Ordering::Greater || power_cmp(meter, &next, k, &abs)? != Ordering::Greater {
        return Err(invalid);
    }
    match (&evidence.exact_value, comparison) {
        (Some(value), Ordering::Equal) => {
            meter.size(value.bit_len())?;
            let expected = if n < &Integer::zero() {
                -floor
            } else {
                floor.clone()
            };
            if *value != expected {
                return Err(invalid);
            }
        }
        (None, Ordering::Less) => {}
        _ => return Err(invalid),
    }
    Ok(())
}

pub fn integer_nth_root(
    ctx: &EvaluationContext,
    n: &Integer,
    k: u32,
) -> Result<IntegerNthRoot, ExactRootError> {
    admit(ctx, n, k)?;
    let mut meter = Meter::new(ctx);
    let result = generate(&mut meter, n, k)?;
    verify_integer_with_meter(&mut meter, n, k, &result)?;
    Ok(result)
}

pub fn verify_integer_nth_root(
    ctx: &EvaluationContext,
    n: &Integer,
    k: u32,
    evidence: &IntegerNthRoot,
) -> Result<(), ExactRootError> {
    admit(ctx, n, k)?;
    verify_integer_with_meter(&mut Meter::new(ctx), n, k, evidence)
}

pub fn rational_nth_root(
    ctx: &EvaluationContext,
    n: &Rational,
    k: u32,
) -> Result<RationalNthRoot, ExactRootError> {
    admit(ctx, n.numerator(), k)?;
    admit(ctx, n.denominator(), k)?;
    let mut meter = Meter::new(ctx);
    let numerator_root = generate(&mut meter, n.numerator(), k)?;
    let denominator_root = generate(&mut meter, n.denominator(), k)?;
    let value = match (&numerator_root.exact_value, &denominator_root.exact_value) {
        (Some(p), Some(q)) => {
            meter.charge(1)?;
            Some(
                Rational::new(p.clone(), q.clone())
                    .map_err(|_| ExactRootError::InvalidCertificate)?,
            )
        }
        _ => None,
    };
    let result = RationalNthRoot {
        numerator_root,
        denominator_root,
        value,
    };
    verify_rational_with_meter(&mut meter, n, k, &result)?;
    Ok(result)
}

pub fn verify_rational_nth_root(
    ctx: &EvaluationContext,
    n: &Rational,
    k: u32,
    evidence: &RationalNthRoot,
) -> Result<(), ExactRootError> {
    admit(ctx, n.numerator(), k)?;
    admit(ctx, n.denominator(), k)?;
    if let Some(value) = &evidence.value {
        ctx.check_rational(value)?;
    }
    verify_rational_with_meter(&mut Meter::new(ctx), n, k, evidence)
}

fn verify_rational_with_meter(
    meter: &mut Meter,
    n: &Rational,
    k: u32,
    evidence: &RationalNthRoot,
) -> Result<(), ExactRootError> {
    verify_integer_with_meter(meter, n.numerator(), k, &evidence.numerator_root)?;
    verify_integer_with_meter(meter, n.denominator(), k, &evidence.denominator_root)?;
    meter.charge(1)?;
    // In reduced p/q, a rational kth root exists exactly when both
    // magnitudes are kth powers; their integer roots remain coprime.
    match (
        &evidence.numerator_root.exact_value,
        &evidence.denominator_root.exact_value,
        &evidence.value,
    ) {
        (Some(p), Some(q), Some(value)) if value.numerator() == p && value.denominator() == q => {
            Ok(())
        }
        (None, _, None) | (_, None, None) => Ok(()),
        _ => Err(ExactRootError::InvalidCertificate),
    }
}
