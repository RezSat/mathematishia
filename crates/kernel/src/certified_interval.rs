//! Exact finite rational enclosures, with explicit resource and domain errors.

use std::cmp::Ordering;

use mathema::{Integer, Rational};

use crate::checked_rational_arithmetic::compute;
use crate::exact_scalar::generate;
use crate::integer_congruence::Meter;
use crate::{
    CheckedRationalError, CheckedRationalOp, EvaluationContext, EvaluationError, ExactRootError,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalError {
    InvalidInterval,
    InvalidPrecision,
    InvalidWidth,
    Undefined,
    UnsupportedDomain,
    ZeroInDivisor,
    TermLimit,
    InvalidCertificate,
    Evaluation(EvaluationError),
    Rational(CheckedRationalError),
    Root(ExactRootError),
}

impl From<EvaluationError> for IntervalError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

impl From<CheckedRationalError> for IntervalError {
    fn from(value: CheckedRationalError) -> Self {
        Self::Rational(value)
    }
}

impl From<ExactRootError> for IntervalError {
    fn from(value: ExactRootError) -> Self {
        Self::Root(value)
    }
}

/// A finite closed interval over exact rationals, with lower <= upper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RationalInterval {
    lower: Rational,
    upper: Rational,
}

impl RationalInterval {
    pub fn new(
        ctx: &EvaluationContext,
        lower: Rational,
        upper: Rational,
    ) -> Result<Self, IntervalError> {
        ctx.check_rational(&lower)?;
        ctx.check_rational(&upper)?;
        interval(&mut Meter::new(ctx), lower, upper)
    }

    pub fn lower(&self) -> &Rational {
        &self.lower
    }

    pub fn upper(&self) -> &Rational {
        &self.upper
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalOp {
    Add,
    Subtract,
    Multiply,
    Divide,
}

pub(crate) fn integer(n: i64) -> Rational {
    Rational::from(Integer::from(n))
}

pub(crate) fn rational_abs(n: &Rational) -> Rational {
    if n.numerator() < &Integer::zero() {
        -n
    } else {
        n.clone()
    }
}

pub(crate) fn rop(
    meter: &mut Meter,
    a: &Rational,
    b: &Rational,
    op: CheckedRationalOp,
) -> Result<Rational, IntervalError> {
    Ok(compute(meter, a, b, op)?)
}

pub(crate) fn compare(
    meter: &mut Meter,
    a: &Rational,
    b: &Rational,
) -> Result<Ordering, IntervalError> {
    let left = meter.mul(a.numerator(), b.denominator())?;
    let right = meter.mul(b.numerator(), a.denominator())?;
    Ok(left.cmp(&right))
}

pub(crate) fn interval(
    meter: &mut Meter,
    lower: Rational,
    upper: Rational,
) -> Result<RationalInterval, IntervalError> {
    if compare(meter, &lower, &upper)? == Ordering::Greater {
        return Err(IntervalError::InvalidInterval);
    }
    Ok(RationalInterval { lower, upper })
}

pub(crate) fn admit_interval(
    ctx: &EvaluationContext,
    value: &RationalInterval,
) -> Result<(), IntervalError> {
    ctx.check_rational(value.lower())?;
    ctx.check_rational(value.upper())?;
    Ok(())
}

pub(crate) fn admit_width(ctx: &EvaluationContext, width: &Rational) -> Result<(), IntervalError> {
    ctx.check_rational(width)?;
    if width.numerator() <= &Integer::zero() {
        return Err(IntervalError::InvalidWidth);
    }
    Ok(())
}

pub(crate) fn width_at_most(
    meter: &mut Meter,
    value: &RationalInterval,
    width: &Rational,
) -> Result<bool, IntervalError> {
    let actual = rop(
        meter,
        value.upper(),
        value.lower(),
        CheckedRationalOp::Subtract,
    )?;
    Ok(compare(meter, &actual, width)? != Ordering::Greater)
}

fn multiply(
    meter: &mut Meter,
    a: &RationalInterval,
    b: &RationalInterval,
) -> Result<RationalInterval, IntervalError> {
    use CheckedRationalOp::Multiply;
    let products = [
        rop(meter, a.lower(), b.lower(), Multiply)?,
        rop(meter, a.lower(), b.upper(), Multiply)?,
        rop(meter, a.upper(), b.lower(), Multiply)?,
        rop(meter, a.upper(), b.upper(), Multiply)?,
    ];
    let mut lower = &products[0];
    let mut upper = &products[0];
    for p in &products[1..] {
        if compare(meter, p, lower)? == Ordering::Less {
            lower = p;
        }
        if compare(meter, p, upper)? == Ordering::Greater {
            upper = p;
        }
    }
    interval(meter, lower.clone(), upper.clone())
}

fn reciprocal(meter: &mut Meter, a: &RationalInterval) -> Result<RationalInterval, IntervalError> {
    if a.lower().numerator() <= &Integer::zero() && a.upper().numerator() >= &Integer::zero() {
        return Err(IntervalError::ZeroInDivisor);
    }
    let one = integer(1);
    let lower = rop(meter, &one, a.upper(), CheckedRationalOp::Divide)?;
    let upper = rop(meter, &one, a.lower(), CheckedRationalOp::Divide)?;
    interval(meter, lower, upper)
}

fn operate(
    meter: &mut Meter,
    a: &RationalInterval,
    b: &RationalInterval,
    op: IntervalOp,
) -> Result<RationalInterval, IntervalError> {
    match op {
        IntervalOp::Add => {
            let lower = rop(meter, a.lower(), b.lower(), CheckedRationalOp::Add)?;
            let upper = rop(meter, a.upper(), b.upper(), CheckedRationalOp::Add)?;
            interval(meter, lower, upper)
        }
        IntervalOp::Subtract => {
            let lower = rop(meter, a.lower(), b.upper(), CheckedRationalOp::Subtract)?;
            let upper = rop(meter, a.upper(), b.lower(), CheckedRationalOp::Subtract)?;
            interval(meter, lower, upper)
        }
        IntervalOp::Multiply => multiply(meter, a, b),
        IntervalOp::Divide => {
            let inverse = reciprocal(meter, b)?;
            multiply(meter, a, &inverse)
        }
    }
}

/// Endpoint formulas enclose every pair of admitted real values.
pub fn interval_arithmetic(
    ctx: &EvaluationContext,
    a: &RationalInterval,
    b: &RationalInterval,
    op: IntervalOp,
) -> Result<RationalInterval, IntervalError> {
    admit_interval(ctx, a)?;
    admit_interval(ctx, b)?;
    let mut meter = Meter::new(ctx);
    let result = operate(&mut meter, a, b, op)?;
    admit_interval(ctx, &result)?;
    Ok(result)
}

pub fn verify_interval_arithmetic(
    ctx: &EvaluationContext,
    a: &RationalInterval,
    b: &RationalInterval,
    op: IntervalOp,
    result: &RationalInterval,
) -> Result<(), IntervalError> {
    admit_interval(ctx, a)?;
    admit_interval(ctx, b)?;
    admit_interval(ctx, result)?;
    if operate(&mut Meter::new(ctx), a, b, op)? != *result {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}

pub fn interval_reciprocal(
    ctx: &EvaluationContext,
    a: &RationalInterval,
) -> Result<RationalInterval, IntervalError> {
    admit_interval(ctx, a)?;
    let result = reciprocal(&mut Meter::new(ctx), a)?;
    admit_interval(ctx, &result)?;
    Ok(result)
}

pub fn verify_interval_reciprocal(
    ctx: &EvaluationContext,
    a: &RationalInterval,
    result: &RationalInterval,
) -> Result<(), IntervalError> {
    admit_interval(ctx, a)?;
    admit_interval(ctx, result)?;
    if reciprocal(&mut Meter::new(ctx), a)? != *result {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SqrtEnclosure {
    pub precision: u32,
    pub scaled_floor: Integer,
    pub interval: RationalInterval,
}

fn admit_sqrt(ctx: &EvaluationContext, q: &Rational, p: u32) -> Result<(), IntervalError> {
    ctx.check_rational(q)?;
    if !(1..=256).contains(&p) {
        return Err(IntervalError::InvalidPrecision);
    }
    if q.numerator() < &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    Ok(())
}

fn scaled_radicand(
    meter: &mut Meter,
    q: &Rational,
    p: u32,
) -> Result<(Integer, Integer), IntervalError> {
    let mut scale = Integer::one();
    let two = Integer::from(2);
    for _ in 0..p {
        scale = meter.mul(&scale, &two)?;
    }
    let square = meter.mul(&scale, &scale)?;
    let numerator = meter.mul(q.numerator(), &square)?;
    Ok((scale, numerator))
}

fn check_scaled_floor(
    meter: &mut Meter,
    q: &Rational,
    scale: &Integer,
    numerator: &Integer,
    k: &Integer,
) -> Result<RationalInterval, IntervalError> {
    meter.size(k.bit_len())?;
    if k < &Integer::zero() {
        return Err(IntervalError::InvalidCertificate);
    }
    let k_square = meter.mul(k, k)?;
    let lower = meter.mul(&k_square, q.denominator())?;
    let next = meter.add(k, &Integer::one())?;
    let next_square = meter.mul(&next, &next)?;
    let upper = meter.mul(&next_square, q.denominator())?;
    if &lower > numerator || &upper <= numerator {
        return Err(IntervalError::InvalidCertificate);
    }
    meter.charge(2)?;
    let lower_endpoint =
        Rational::new(k.clone(), scale.clone()).map_err(|_| IntervalError::InvalidCertificate)?;
    let upper_endpoint = if &lower == numerator {
        lower_endpoint.clone()
    } else {
        Rational::new(next, scale.clone()).map_err(|_| IntervalError::InvalidCertificate)?
    };
    interval(meter, lower_endpoint, upper_endpoint)
}

/// Width at most 2^-precision; exact singleton if the scaled square is exact.
pub fn sqrt_enclosure(
    ctx: &EvaluationContext,
    q: &Rational,
    precision: u32,
) -> Result<SqrtEnclosure, IntervalError> {
    sqrt_with_meter(ctx, q, precision, &mut Meter::new(ctx))
}

pub(crate) fn sqrt_with_meter(
    ctx: &EvaluationContext,
    q: &Rational,
    precision: u32,
    meter: &mut Meter,
) -> Result<SqrtEnclosure, IntervalError> {
    admit_sqrt(ctx, q, precision)?;
    let (scale, numerator) = scaled_radicand(meter, q, precision)?;
    let floor = meter.divide(&numerator, q.denominator())?.0;
    let root = generate(meter, &floor, 2)?.magnitude_floor;
    let interval = check_scaled_floor(meter, q, &scale, &numerator, &root)?;
    admit_interval(ctx, &interval)?;
    Ok(SqrtEnclosure {
        precision,
        scaled_floor: root,
        interval,
    })
}

pub fn verify_sqrt_enclosure(
    ctx: &EvaluationContext,
    q: &Rational,
    precision: u32,
    evidence: &SqrtEnclosure,
) -> Result<(), IntervalError> {
    verify_sqrt_with_meter(ctx, q, precision, evidence, &mut Meter::new(ctx))
}

pub(crate) fn verify_sqrt_with_meter(
    ctx: &EvaluationContext,
    q: &Rational,
    precision: u32,
    evidence: &SqrtEnclosure,
    meter: &mut Meter,
) -> Result<(), IntervalError> {
    admit_sqrt(ctx, q, precision)?;
    admit_interval(ctx, &evidence.interval)?;
    if evidence.precision != precision {
        return Err(IntervalError::InvalidCertificate);
    }
    let (scale, numerator) = scaled_radicand(meter, q, precision)?;
    let expected = check_scaled_floor(meter, q, &scale, &numerator, &evidence.scaled_floor)?;
    if expected != evidence.interval {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpEnclosure {
    /// Highest Taylor degree included; zero includes the constant term.
    pub degree: u32,
    pub partial_sum: Rational,
    pub tail_bound: Rational,
    pub interval: RationalInterval,
}

fn admit_exp(ctx: &EvaluationContext, x: &Rational, width: &Rational) -> Result<(), IntervalError> {
    ctx.check_rational(x)?;
    admit_width(ctx, width)?;
    if rational_abs(x).numerator() > x.denominator() {
        return Err(IntervalError::UnsupportedDomain);
    }
    Ok(())
}

fn next_exp_term(
    meter: &mut Meter,
    term: &Rational,
    x: &Rational,
    degree: u32,
) -> Result<Rational, IntervalError> {
    let product = rop(meter, term, x, CheckedRationalOp::Multiply)?;
    rop(
        meter,
        &product,
        &integer(i64::from(degree) + 1),
        CheckedRationalOp::Divide,
    )
}

fn exp_tail(
    meter: &mut Meter,
    next: &Rational,
    abs_x: &Rational,
    degree: u32,
) -> Result<Rational, IntervalError> {
    let ratio = rop(
        meter,
        abs_x,
        &integer(i64::from(degree) + 2),
        CheckedRationalOp::Divide,
    )?;
    let denominator = rop(meter, &integer(1), &ratio, CheckedRationalOp::Subtract)?;
    rop(
        meter,
        &rational_abs(next),
        &denominator,
        CheckedRationalOp::Divide,
    )
}

fn symmetric_interval(
    meter: &mut Meter,
    sum: &Rational,
    bound: &Rational,
) -> Result<RationalInterval, IntervalError> {
    let lower = rop(meter, sum, bound, CheckedRationalOp::Subtract)?;
    let upper = rop(meter, sum, bound, CheckedRationalOp::Add)?;
    interval(meter, lower, upper)
}

pub fn exp_small_enclosure(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
) -> Result<ExpEnclosure, IntervalError> {
    exp_small_with_meter(ctx, x, width, &mut Meter::new(ctx))
}

pub(crate) fn exp_small_with_meter(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    meter: &mut Meter,
) -> Result<ExpEnclosure, IntervalError> {
    admit_exp(ctx, x, width)?;
    let mut sum = integer(1);
    let mut term = integer(1);
    let abs_x = rational_abs(x);
    for degree in 0..=256 {
        let next = next_exp_term(meter, &term, x, degree)?;
        let bound = exp_tail(meter, &next, &abs_x, degree)?;
        let interval = symmetric_interval(meter, &sum, &bound)?;
        if width_at_most(meter, &interval, width)? {
            let result = ExpEnclosure {
                degree,
                partial_sum: sum,
                tail_bound: bound,
                interval,
            };
            admit_interval(ctx, &result.interval)?;
            ctx.check_rational(&result.partial_sum)?;
            ctx.check_rational(&result.tail_bound)?;
            verify_exp_with_meter(meter, x, width, &result)?;
            return Ok(result);
        }
        if degree == 256 {
            break;
        }
        sum = rop(meter, &sum, &next, CheckedRationalOp::Add)?;
        term = next;
    }
    Err(IntervalError::TermLimit)
}

pub fn verify_exp_small_enclosure(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    evidence: &ExpEnclosure,
) -> Result<(), IntervalError> {
    verify_exp_small_with_meter(ctx, x, width, evidence, &mut Meter::new(ctx))
}

pub(crate) fn verify_exp_small_with_meter(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    evidence: &ExpEnclosure,
    meter: &mut Meter,
) -> Result<(), IntervalError> {
    admit_exp(ctx, x, width)?;
    admit_interval(ctx, &evidence.interval)?;
    ctx.check_rational(&evidence.partial_sum)?;
    ctx.check_rational(&evidence.tail_bound)?;
    verify_exp_with_meter(meter, x, width, evidence)
}

fn verify_exp_with_meter(
    meter: &mut Meter,
    x: &Rational,
    width: &Rational,
    evidence: &ExpEnclosure,
) -> Result<(), IntervalError> {
    if evidence.degree > 256 {
        return Err(IntervalError::InvalidCertificate);
    }
    let mut sum = integer(1);
    let mut term = integer(1);
    for degree in 0..evidence.degree {
        term = next_exp_term(meter, &term, x, degree)?;
        sum = rop(meter, &sum, &term, CheckedRationalOp::Add)?;
    }
    let next = next_exp_term(meter, &term, x, evidence.degree)?;
    let bound = exp_tail(meter, &next, &rational_abs(x), evidence.degree)?;
    let interval = symmetric_interval(meter, &sum, &bound)?;
    if sum != evidence.partial_sum
        || bound != evidence.tail_bound
        || interval != evidence.interval
        || !width_at_most(meter, &interval, width)?
    {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}
