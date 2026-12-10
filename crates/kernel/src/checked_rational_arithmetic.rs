//! Checked rational arithmetic with cancellation before products.

use mathema::{Integer, Rational};

use crate::integer_congruence::Meter;
use crate::{EvaluationContext, EvaluationError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckedRationalOp {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckedRationalError {
    Evaluation(EvaluationError),
    InvalidCertificate,
}

impl From<EvaluationError> for CheckedRationalError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

fn exact_divide(
    meter: &mut Meter,
    a: &Integer,
    b: &Integer,
) -> Result<Integer, CheckedRationalError> {
    let (quotient, remainder) = meter.divide(a, b)?;
    if !remainder.is_zero() {
        return Err(CheckedRationalError::InvalidCertificate);
    }
    Ok(quotient)
}

fn normalized(meter: &mut Meter, n: Integer, d: Integer) -> Result<Rational, CheckedRationalError> {
    meter.charge(1)?;
    Rational::new(n, d).map_err(|_| EvaluationError::DivisionByZero.into())
}

fn check_operands(meter: &mut Meter, a: &Rational, b: &Rational) -> Result<(), EvaluationError> {
    meter.charge(1)?;
    for n in [
        a.numerator(),
        a.denominator(),
        b.numerator(),
        b.denominator(),
    ] {
        meter.size(n.bit_len())?;
    }
    Ok(())
}

fn product(
    meter: &mut Meter,
    p: &Integer,
    q: &Integer,
    r: &Integer,
    s: &Integer,
) -> Result<Rational, CheckedRationalError> {
    if q.is_zero() || s.is_zero() {
        return Err(EvaluationError::DivisionByZero.into());
    }
    if p.is_zero() || r.is_zero() {
        return Ok(Rational::from(Integer::zero()));
    }
    let g1 = meter.gcd(p, s)?;
    let g2 = meter.gcd(r, q)?;
    let p = exact_divide(meter, p, &g1)?;
    let s = exact_divide(meter, s, &g1)?;
    let r = exact_divide(meter, r, &g2)?;
    let q = exact_divide(meter, q, &g2)?;
    let numerator = meter.mul(&p, &r)?;
    let denominator = meter.mul(&q, &s)?;
    normalized(meter, numerator, denominator)
}

fn add(
    meter: &mut Meter,
    a: &Rational,
    b: &Rational,
    subtract: bool,
) -> Result<Rational, CheckedRationalError> {
    let g = meter.gcd(a.denominator(), b.denominator())?;
    let u = exact_divide(meter, a.denominator(), &g)?;
    let v = exact_divide(meter, b.denominator(), &g)?;
    let av = meter.mul(a.numerator(), &v)?;
    let bu = meter.mul(b.numerator(), &u)?;
    let n = if subtract {
        meter.sub(&av, &bu)?
    } else {
        meter.add(&av, &bu)?
    };
    if n.is_zero() {
        return Ok(Rational::from(Integer::zero()));
    }
    let h = meter.gcd(&n, &g)?;
    let numerator = exact_divide(meter, &n, &h)?;
    let d_h = exact_divide(meter, b.denominator(), &h)?;
    let denominator = meter.mul(&u, &d_h)?;
    normalized(meter, numerator, denominator)
}

pub(crate) fn compute(
    meter: &mut Meter,
    a: &Rational,
    b: &Rational,
    op: CheckedRationalOp,
) -> Result<Rational, CheckedRationalError> {
    check_operands(meter, a, b)?;
    match op {
        CheckedRationalOp::Add => add(meter, a, b, false),
        CheckedRationalOp::Subtract => add(meter, a, b, true),
        CheckedRationalOp::Multiply => product(
            meter,
            a.numerator(),
            a.denominator(),
            b.numerator(),
            b.denominator(),
        ),
        CheckedRationalOp::Divide => product(
            meter,
            a.numerator(),
            a.denominator(),
            b.denominator(),
            b.numerator(),
        ),
    }
}

fn verify_with_meter(
    meter: &mut Meter,
    a: &Rational,
    b: &Rational,
    op: CheckedRationalOp,
    result: &Rational,
) -> Result<(), CheckedRationalError> {
    check_operands(meter, a, b)?;
    check_operands(meter, result, b)?;
    let valid = match op {
        CheckedRationalOp::Add => compute(meter, result, b, CheckedRationalOp::Subtract)? == *a,
        CheckedRationalOp::Subtract => compute(meter, result, b, CheckedRationalOp::Add)? == *a,
        CheckedRationalOp::Multiply if b.numerator().is_zero() => result.numerator().is_zero(),
        CheckedRationalOp::Multiply => compute(meter, result, b, CheckedRationalOp::Divide)? == *a,
        CheckedRationalOp::Divide if b.numerator().is_zero() => {
            return Err(EvaluationError::DivisionByZero.into());
        }
        CheckedRationalOp::Divide => compute(meter, result, b, CheckedRationalOp::Multiply)? == *a,
    };
    if !valid {
        return Err(CheckedRationalError::InvalidCertificate);
    }
    Ok(())
}

/// Exact Q operation. Reduced factors are metered before multiplication;
/// the inverse-operation checker uses the same cumulative meter.
pub fn checked_rational_arithmetic(
    ctx: &EvaluationContext,
    a: &Rational,
    b: &Rational,
    op: CheckedRationalOp,
) -> Result<Rational, CheckedRationalError> {
    ctx.check_rational(a)?;
    ctx.check_rational(b)?;
    let mut meter = Meter::new(ctx);
    let result = compute(&mut meter, a, b, op)?;
    ctx.check_rational(&result)?;
    verify_with_meter(&mut meter, a, b, op, &result)?;
    Ok(result)
}

pub fn verify_checked_rational_arithmetic(
    ctx: &EvaluationContext,
    a: &Rational,
    b: &Rational,
    op: CheckedRationalOp,
    result: &Rational,
) -> Result<(), CheckedRationalError> {
    ctx.check_rational(a)?;
    ctx.check_rational(b)?;
    ctx.check_rational(result)?;
    verify_with_meter(&mut Meter::new(ctx), a, b, op, result)
}
