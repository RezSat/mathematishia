//! Certified real constants and logarithms using exact rational series.

use std::cmp::Ordering;

use mathema::Rational;

use crate::certified_interval::{
    admit_interval, admit_width, compare, integer, interval, rational_abs, rop, width_at_most,
};
use crate::integer_congruence::Meter;
use crate::{CheckedRationalOp, EvaluationContext, IntervalError, RationalInterval};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArctanSeriesCertificate {
    pub terms: u32,
    pub partial_sum: Rational,
    pub next_term: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PiEnclosure {
    pub atan_one_fifth: ArctanSeriesCertificate,
    pub atan_one_over_239: ArctanSeriesCertificate,
    pub interval: RationalInterval,
}

fn atan_start(z: Rational) -> ArctanSeriesCertificate {
    ArctanSeriesCertificate {
        terms: 0,
        partial_sum: integer(0),
        next_term: z,
    }
}

fn atan_advance(
    meter: &mut Meter,
    state: &mut ArctanSeriesCertificate,
    z_square: &Rational,
) -> Result<(), IntervalError> {
    use CheckedRationalOp::*;
    state.partial_sum = rop(meter, &state.partial_sum, &state.next_term, Add)?;
    let power = rop(meter, &state.next_term, z_square, Multiply)?;
    let scaled = rop(
        meter,
        &power,
        &integer(2 * i64::from(state.terms) + 1),
        Multiply,
    )?;
    state.next_term = -rop(
        meter,
        &scaled,
        &integer(2 * i64::from(state.terms) + 3),
        Divide,
    )?;
    state.terms += 1;
    Ok(())
}

fn atan_interval(
    meter: &mut Meter,
    state: &ArctanSeriesCertificate,
) -> Result<RationalInterval, IntervalError> {
    let adjacent = rop(
        meter,
        &state.partial_sum,
        &state.next_term,
        CheckedRationalOp::Add,
    )?;
    if state.next_term.numerator() < &mathema::Integer::zero() {
        interval(meter, adjacent, state.partial_sum.clone())
    } else {
        interval(meter, state.partial_sum.clone(), adjacent)
    }
}

fn machin_interval(
    meter: &mut Meter,
    a: &ArctanSeriesCertificate,
    b: &ArctanSeriesCertificate,
) -> Result<RationalInterval, IntervalError> {
    use CheckedRationalOp::*;
    let a = atan_interval(meter, a)?;
    let b = atan_interval(meter, b)?;
    let al = rop(meter, &integer(16), a.lower(), Multiply)?;
    let au = rop(meter, &integer(16), a.upper(), Multiply)?;
    let bl = rop(meter, &integer(4), b.lower(), Multiply)?;
    let bu = rop(meter, &integer(4), b.upper(), Multiply)?;
    let lower = rop(meter, &al, &bu, Subtract)?;
    let upper = rop(meter, &au, &bl, Subtract)?;
    interval(meter, lower, upper)
}

fn fraction(meter: &mut Meter, denominator: i64) -> Result<Rational, IntervalError> {
    rop(
        meter,
        &integer(1),
        &integer(denominator),
        CheckedRationalOp::Divide,
    )
}

/// Machin: pi = 16 atan(1/5) - 4 atan(1/239). The alternating
/// next term bounds each arctangent, with directed endpoint subtraction.
pub fn pi_enclosure(
    ctx: &EvaluationContext,
    width: &Rational,
) -> Result<PiEnclosure, IntervalError> {
    pi_with_meter(ctx, width, &mut Meter::new(ctx))
}

pub(crate) fn pi_with_meter(
    ctx: &EvaluationContext,
    width: &Rational,
    meter: &mut Meter,
) -> Result<PiEnclosure, IntervalError> {
    admit_width(ctx, width)?;
    let a = fraction(meter, 5)?;
    let b = fraction(meter, 239)?;
    let a_square = rop(meter, &a, &a, CheckedRationalOp::Multiply)?;
    let b_square = rop(meter, &b, &b, CheckedRationalOp::Multiply)?;
    let mut a_state = atan_start(a);
    let mut b_state = atan_start(b);
    for _ in 0..128 {
        atan_advance(meter, &mut a_state, &a_square)?;
        atan_advance(meter, &mut b_state, &b_square)?;
        let interval = machin_interval(meter, &a_state, &b_state)?;
        if width_at_most(meter, &interval, width)? {
            let result = PiEnclosure {
                atan_one_fifth: a_state,
                atan_one_over_239: b_state,
                interval,
            };
            admit_interval(ctx, &result.interval)?;
            for value in [
                &result.atan_one_fifth.partial_sum,
                &result.atan_one_fifth.next_term,
                &result.atan_one_over_239.partial_sum,
                &result.atan_one_over_239.next_term,
            ] {
                ctx.check_rational(value)?;
            }
            verify_pi_with_meter(meter, width, &result)?;
            return Ok(result);
        }
    }
    Err(IntervalError::TermLimit)
}

fn verify_atan(
    meter: &mut Meter,
    denominator: i64,
    evidence: &ArctanSeriesCertificate,
) -> Result<(), IntervalError> {
    if !(1..=128).contains(&evidence.terms) {
        return Err(IntervalError::InvalidCertificate);
    }
    let z = fraction(meter, denominator)?;
    let square = rop(meter, &z, &z, CheckedRationalOp::Multiply)?;
    let mut expected = atan_start(z);
    for _ in 0..evidence.terms {
        atan_advance(meter, &mut expected, &square)?;
    }
    if expected != *evidence {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}

pub(crate) fn verify_pi_with_meter(
    meter: &mut Meter,
    width: &Rational,
    evidence: &PiEnclosure,
) -> Result<(), IntervalError> {
    verify_atan(meter, 5, &evidence.atan_one_fifth)?;
    verify_atan(meter, 239, &evidence.atan_one_over_239)?;
    let expected = machin_interval(meter, &evidence.atan_one_fifth, &evidence.atan_one_over_239)?;
    if expected != evidence.interval || !width_at_most(meter, &expected, width)? {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}

pub fn verify_pi_enclosure(
    ctx: &EvaluationContext,
    width: &Rational,
    evidence: &PiEnclosure,
) -> Result<(), IntervalError> {
    admit_width(ctx, width)?;
    admit_interval(ctx, &evidence.interval)?;
    for value in [
        &evidence.atan_one_fifth.partial_sum,
        &evidence.atan_one_fifth.next_term,
        &evidence.atan_one_over_239.partial_sum,
        &evidence.atan_one_over_239.next_term,
    ] {
        ctx.check_rational(value)?;
    }
    verify_pi_with_meter(&mut Meter::new(ctx), width, evidence)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEnclosure {
    pub terms: u32,
    pub partial_sum: Rational,
    pub tail_bound: Rational,
    pub interval: RationalInterval,
}

fn admit_log(ctx: &EvaluationContext, x: &Rational, width: &Rational) -> Result<(), IntervalError> {
    ctx.check_rational(x)?;
    admit_width(ctx, width)?;
    if x.numerator() <= &mathema::Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    Ok(())
}

fn check_log_domain(meter: &mut Meter, x: &Rational) -> Result<(), IntervalError> {
    let half = fraction(meter, 2)?;
    if compare(meter, x, &half)? == Ordering::Less
        || compare(meter, x, &integer(2))? == Ordering::Greater
    {
        return Err(IntervalError::UnsupportedDomain);
    }
    Ok(())
}

fn log_ratio(meter: &mut Meter, x: &Rational) -> Result<Rational, IntervalError> {
    use CheckedRationalOp::*;
    let numerator = rop(meter, x, &integer(1), Subtract)?;
    let denominator = rop(meter, x, &integer(1), Add)?;
    rop(meter, &numerator, &denominator, Divide)
}

fn log_term(meter: &mut Meter, power: &Rational, terms: u32) -> Result<Rational, IntervalError> {
    let twice = rop(meter, &integer(2), power, CheckedRationalOp::Multiply)?;
    rop(
        meter,
        &twice,
        &integer(2 * i64::from(terms) + 1),
        CheckedRationalOp::Divide,
    )
}

fn log_tail(
    meter: &mut Meter,
    power: &Rational,
    z_square: &Rational,
    terms: u32,
) -> Result<Rational, IntervalError> {
    let first = log_term(meter, &rational_abs(power), terms)?;
    let denominator = rop(meter, &integer(1), z_square, CheckedRationalOp::Subtract)?;
    rop(meter, &first, &denominator, CheckedRationalOp::Divide)
}

fn log_interval(
    meter: &mut Meter,
    sum: &Rational,
    bound: &Rational,
    z: &Rational,
) -> Result<RationalInterval, IntervalError> {
    if z.numerator() < &mathema::Integer::zero() {
        let lower = rop(meter, sum, bound, CheckedRationalOp::Subtract)?;
        interval(meter, lower, sum.clone())
    } else {
        let upper = rop(meter, sum, bound, CheckedRationalOp::Add)?;
        interval(meter, sum.clone(), upper)
    }
}

/// Real natural log on [1/2,2], using the signed atanh-series tail.
pub fn log_near_one_enclosure(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
) -> Result<LogEnclosure, IntervalError> {
    log_near_one_with_meter(ctx, x, width, &mut Meter::new(ctx))
}

pub(crate) fn log_near_one_with_meter(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    meter: &mut Meter,
) -> Result<LogEnclosure, IntervalError> {
    admit_log(ctx, x, width)?;
    check_log_domain(meter, x)?;
    let z = log_ratio(meter, x)?;
    let square = rop(meter, &z, &z, CheckedRationalOp::Multiply)?;
    let mut power = z.clone();
    let mut sum = integer(0);
    for terms in 0..=256 {
        if terms > 0 || z.numerator().is_zero() {
            let bound = log_tail(meter, &power, &square, terms)?;
            let interval = log_interval(meter, &sum, &bound, &z)?;
            if width_at_most(meter, &interval, width)? {
                let result = LogEnclosure {
                    terms,
                    partial_sum: sum,
                    tail_bound: bound,
                    interval,
                };
                admit_interval(ctx, &result.interval)?;
                ctx.check_rational(&result.partial_sum)?;
                ctx.check_rational(&result.tail_bound)?;
                verify_log_with_meter(meter, x, width, &result)?;
                return Ok(result);
            }
        }
        if terms == 256 {
            break;
        }
        let term = log_term(meter, &power, terms)?;
        sum = rop(meter, &sum, &term, CheckedRationalOp::Add)?;
        power = rop(meter, &power, &square, CheckedRationalOp::Multiply)?;
    }
    Err(IntervalError::TermLimit)
}

fn verify_log_with_meter(
    meter: &mut Meter,
    x: &Rational,
    width: &Rational,
    evidence: &LogEnclosure,
) -> Result<(), IntervalError> {
    let z = log_ratio(meter, x)?;
    if evidence.terms > 256 || (evidence.terms == 0 && !z.numerator().is_zero()) {
        return Err(IntervalError::InvalidCertificate);
    }
    let square = rop(meter, &z, &z, CheckedRationalOp::Multiply)?;
    let mut power = z.clone();
    let mut sum = integer(0);
    for terms in 0..evidence.terms {
        let term = log_term(meter, &power, terms)?;
        sum = rop(meter, &sum, &term, CheckedRationalOp::Add)?;
        power = rop(meter, &power, &square, CheckedRationalOp::Multiply)?;
    }
    let bound = log_tail(meter, &power, &square, evidence.terms)?;
    let expected = log_interval(meter, &sum, &bound, &z)?;
    if evidence.partial_sum != sum
        || evidence.tail_bound != bound
        || evidence.interval != expected
        || !width_at_most(meter, &expected, width)?
    {
        return Err(IntervalError::InvalidCertificate);
    }
    Ok(())
}

pub fn verify_log_near_one_enclosure(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    evidence: &LogEnclosure,
) -> Result<(), IntervalError> {
    verify_log_near_one_with_meter(ctx, x, width, evidence, &mut Meter::new(ctx))
}

pub(crate) fn verify_log_near_one_with_meter(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    evidence: &LogEnclosure,
    meter: &mut Meter,
) -> Result<(), IntervalError> {
    admit_log(ctx, x, width)?;
    admit_interval(ctx, &evidence.interval)?;
    ctx.check_rational(&evidence.partial_sum)?;
    ctx.check_rational(&evidence.tail_bound)?;
    check_log_domain(meter, x)?;
    verify_log_with_meter(meter, x, width, evidence)
}
