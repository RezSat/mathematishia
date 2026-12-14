//! Bounded exact rational enclosures for exp(-x) and log(x).
use crate::certified_constants::{
    LogEnclosure, log_near_one_with_meter, verify_log_near_one_with_meter,
};
use crate::certified_interval::{
    ExpEnclosure, IntervalError, RationalInterval, admit_interval, admit_width, compare,
    exp_small_with_meter, integer, interval, rop, verify_exp_small_with_meter, width_at_most,
};
use crate::integer_congruence::Meter;
use crate::{CheckedRationalOp::*, EvaluationContext};
use mathema::{Integer, Rational};
use std::cmp::Ordering;

pub mod gamma;
pub mod poisson;

fn require(ok: bool) -> Result<(), IntervalError> {
    ok.then_some(()).ok_or(IntervalError::InvalidCertificate)
}

fn probability(ctx: &EvaluationContext, p: &Rational) -> Result<(), IntervalError> {
    ctx.check_rational(p)?;
    if p.numerator() < &Integer::zero() || p.numerator() > p.denominator() {
        return Err(IntervalError::Undefined);
    }
    Ok(())
}

fn point(m: &mut Meter, x: Rational) -> Result<RationalInterval, IntervalError> {
    interval(m, x.clone(), x)
}

fn complement(m: &mut Meter, x: &RationalInterval) -> Result<RationalInterval, IntervalError> {
    let lower = rop(m, &integer(1), x.upper(), Subtract)?;
    let upper = rop(m, &integer(1), x.lower(), Subtract)?;
    interval(m, lower, upper)
}

fn scale_positive(
    m: &mut Meter,
    x: &RationalInterval,
    k: &Rational,
) -> Result<RationalInterval, IntervalError> {
    let lower = rop(m, x.lower(), k, Multiply)?;
    let upper = rop(m, x.upper(), k, Multiply)?;
    interval(m, lower, upper)
}

fn clip_probability(
    m: &mut Meter,
    x: &RationalInterval,
) -> Result<RationalInterval, IntervalError> {
    let lower = if x.lower().numerator() < &Integer::zero() {
        integer(0)
    } else {
        x.lower().clone()
    };
    let upper = if x.upper().numerator() > x.upper().denominator() {
        integer(1)
    } else {
        x.upper().clone()
    };
    interval(m, lower, upper)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decay {
    pub small: ExpEnclosure,
    pub interval: RationalInterval,
}

struct DecayPlan {
    reduced: Rational,
    squarings: u32,
    width: Rational,
    scale: Integer,
}

fn decay_plan(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    width: &Rational,
) -> Result<DecayPlan, IntervalError> {
    ctx.check_rational(x)?;
    admit_width(ctx, width)?;
    if x.numerator() < &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    if compare(m, x, &integer(128))? == Ordering::Greater {
        return Err(IntervalError::UnsupportedDomain);
    }
    let mut reduced = x.clone();
    let mut squarings = 0;
    while reduced.numerator() > reduced.denominator() {
        reduced = rop(m, &reduced, &integer(2), Divide)?;
        squarings += 1;
    }
    // All squared values are in [0,1], so a squaring doubles
    // the previous width at most. Each outward rounding adds <= 2/scale.
    let width = rop(m, width, &integer(8_i64 << squarings), Divide)?;
    let mut scale = Integer::one();
    let mut step = integer(1);
    for _ in 0..=512 {
        if compare(m, &step, &width)? != Ordering::Greater {
            return Ok(DecayPlan {
                reduced: -reduced,
                squarings,
                width,
                scale,
            });
        }
        scale = m.mul(&scale, &Integer::from(2))?;
        step = rop(m, &step, &integer(2), Divide)?;
    }
    Err(IntervalError::InvalidPrecision)
}

fn round_endpoint(
    m: &mut Meter,
    x: &Rational,
    scale: &Integer,
    ceiling: bool,
) -> Result<Rational, IntervalError> {
    require(x.numerator() >= &Integer::zero())?;
    let num = m.mul(x.numerator(), scale)?;
    let (floor, remainder) = m.divide(&num, x.denominator())?;
    let n = if ceiling && !remainder.is_zero() {
        m.add(&floor, &Integer::one())?
    } else {
        floor
    };
    m.charge(1)?;
    Rational::new(n, scale.clone()).map_err(|_| IntervalError::InvalidCertificate)
}

fn rounded(
    m: &mut Meter,
    x: &RationalInterval,
    scale: &Integer,
) -> Result<RationalInterval, IntervalError> {
    let lo = round_endpoint(m, x.lower(), scale, false)?;
    let hi = round_endpoint(m, x.upper(), scale, true)?;
    interval(m, lo, hi)
}

fn square_back(
    m: &mut Meter,
    plan: &DecayPlan,
    small: &ExpEnclosure,
) -> Result<RationalInterval, IntervalError> {
    let clipped = clip_probability(m, &small.interval)?;
    let mut result = rounded(m, &clipped, &plan.scale)?;
    for _ in 0..plan.squarings {
        let lo = rop(m, result.lower(), result.lower(), Multiply)?;
        let hi = rop(m, result.upper(), result.upper(), Multiply)?;
        let square = interval(m, lo, hi)?;
        result = rounded(m, &square, &plan.scale)?;
    }
    Ok(result)
}

fn decay_with_meter(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    width: &Rational,
) -> Result<Decay, IntervalError> {
    let plan = decay_plan(ctx, m, x, width)?;
    let small = exp_small_with_meter(ctx, &plan.reduced, &plan.width, m)?;
    let interval = square_back(m, &plan, &small)?;
    admit_interval(ctx, &interval)?;
    require(width_at_most(m, &interval, width)?)?;
    Ok(Decay { small, interval })
}

fn check_decay(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    width: &Rational,
    proof: &Decay,
) -> Result<(), IntervalError> {
    let plan = decay_plan(ctx, m, x, width)?;
    verify_exp_small_with_meter(ctx, &plan.reduced, &plan.width, &proof.small, m)?;
    admit_interval(ctx, &proof.interval)?;
    require(square_back(m, &plan, &proof.small)? == proof.interval)?;
    require(width_at_most(m, &proof.interval, width)?)
}

/// Absolute enclosure on 0 <= x <= 128; very small positive values
/// can have lower bound zero but are never identified as exactly zero.
pub fn decay(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
) -> Result<Decay, IntervalError> {
    let mut m = Meter::new(ctx);
    decay_with_meter(ctx, &mut m, x, width)
}

pub fn verify_decay(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    proof: &Decay,
) -> Result<(), IntervalError> {
    check_decay(ctx, &mut Meter::new(ctx), x, width, proof)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeLog {
    pub reduced: LogEnclosure,
    pub log_two: Option<LogEnclosure>,
    pub interval: RationalInterval,
}

fn log_plan(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    width: &Rational,
) -> Result<(Rational, i64, Rational), IntervalError> {
    ctx.check_rational(x)?;
    admit_width(ctx, width)?;
    if x.numerator() <= &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    let mut y = x.clone();
    let mut shift: i64 = 0;
    while compare(m, &y, &integer(2))? == Ordering::Greater {
        if shift == 256 {
            return Err(IntervalError::UnsupportedDomain);
        }
        y = rop(m, &y, &integer(2), Divide)?;
        shift += 1;
    }
    while y.numerator() < y.denominator() {
        if shift == -256 {
            return Err(IntervalError::UnsupportedDomain);
        }
        y = rop(m, &y, &integer(2), Multiply)?;
        shift -= 1;
    }
    let target = rop(m, width, &integer(shift.abs() + 1), Divide)?;
    Ok((y, shift, target))
}

fn log_back(
    m: &mut Meter,
    shift: i64,
    reduced: &LogEnclosure,
    log_two: Option<&LogEnclosure>,
) -> Result<RationalInterval, IntervalError> {
    if shift == 0 {
        require(log_two.is_none())?;
        return Ok(reduced.interval.clone());
    }
    let two = log_two.ok_or(IntervalError::InvalidCertificate)?;
    let (lo, hi) = if shift > 0 {
        (two.interval.lower(), two.interval.upper())
    } else {
        (two.interval.upper(), two.interval.lower())
    };
    let low = rop(m, lo, &integer(shift), Multiply)?;
    let high = rop(m, hi, &integer(shift), Multiply)?;
    let low = rop(m, reduced.interval.lower(), &low, Add)?;
    let high = rop(m, reduced.interval.upper(), &high, Add)?;
    interval(m, low, high)
}

fn log_with_meter(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    width: &Rational,
) -> Result<RangeLog, IntervalError> {
    let (y, shift, target) = log_plan(ctx, m, x, width)?;
    let reduced = log_near_one_with_meter(ctx, &y, &target, m)?;
    let log_two = if shift == 0 {
        None
    } else {
        Some(log_near_one_with_meter(ctx, &integer(2), &target, m)?)
    };
    let interval = log_back(m, shift, &reduced, log_two.as_ref())?;
    admit_interval(ctx, &interval)?;
    require(width_at_most(m, &interval, width)?)?;
    Ok(RangeLog {
        reduced,
        log_two,
        interval,
    })
}

fn check_log(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    width: &Rational,
    proof: &RangeLog,
) -> Result<(), IntervalError> {
    let (y, shift, target) = log_plan(ctx, m, x, width)?;
    verify_log_near_one_with_meter(ctx, &y, &target, &proof.reduced, m)?;
    if shift != 0 {
        verify_log_near_one_with_meter(
            ctx,
            &integer(2),
            &target,
            proof
                .log_two
                .as_ref()
                .ok_or(IntervalError::InvalidCertificate)?,
            m,
        )?;
    }
    admit_interval(ctx, &proof.interval)?;
    require(log_back(m, shift, &proof.reduced, proof.log_two.as_ref())? == proof.interval)?;
    require(width_at_most(m, &proof.interval, width)?)
}

pub fn range_log(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
) -> Result<RangeLog, IntervalError> {
    log_with_meter(ctx, &mut Meter::new(ctx), x, width)
}

pub fn verify_range_log(
    ctx: &EvaluationContext,
    x: &Rational,
    width: &Rational,
    proof: &RangeLog,
) -> Result<(), IntervalError> {
    check_log(ctx, &mut Meter::new(ctx), x, width, proof)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uniform {
    pub density: Rational,
    pub cdf: Rational,
    pub mean: Rational,
    pub variance: Rational,
    pub quantile: Rational,
}

/// Closed support density convention, including both endpoints.
pub fn uniform(
    ctx: &EvaluationContext,
    a: &Rational,
    b: &Rational,
    x: &Rational,
    p: &Rational,
) -> Result<Uniform, IntervalError> {
    let mut m = Meter::new(ctx);
    for v in [a, b, x] {
        ctx.check_rational(v)?;
    }
    probability(ctx, p)?;
    if compare(&mut m, a, b)? != Ordering::Less {
        return Err(IntervalError::Undefined);
    }
    let length = rop(&mut m, b, a, Subtract)?;
    let left = compare(&mut m, x, a)?;
    let right = compare(&mut m, x, b)?;
    let density = if left == Ordering::Less || right == Ordering::Greater {
        integer(0)
    } else {
        rop(&mut m, &integer(1), &length, Divide)?
    };
    let cdf = if left != Ordering::Greater {
        integer(0)
    } else if right != Ordering::Less {
        integer(1)
    } else {
        let dx = rop(&mut m, x, a, Subtract)?;
        rop(&mut m, &dx, &length, Divide)?
    };
    let sum = rop(&mut m, a, b, Add)?;
    let mean = rop(&mut m, &sum, &integer(2), Divide)?;
    let square = rop(&mut m, &length, &length, Multiply)?;
    let variance = rop(&mut m, &square, &integer(12), Divide)?;
    let shift = rop(&mut m, p, &length, Multiply)?;
    let quantile = rop(&mut m, a, &shift, Add)?;
    Ok(Uniform {
        density,
        cdf,
        mean,
        variance,
        quantile,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exponential {
    pub decay: Option<Decay>,
    pub density: RationalInterval,
    pub cdf: RationalInterval,
    pub survival: RationalInterval,
    pub mean: Rational,
    pub variance: Rational,
}

fn exponential_input(
    ctx: &EvaluationContext,
    lambda: &Rational,
    width: &Rational,
) -> Result<(), IntervalError> {
    ctx.check_rational(lambda)?;
    admit_width(ctx, width)?;
    if lambda.numerator() <= &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    Ok(())
}

fn exponential_point(
    ctx: &EvaluationContext,
    m: &mut Meter,
    lambda: &Rational,
    x: &Rational,
    width: &Rational,
    witness: Option<&Exponential>,
) -> Result<Exponential, IntervalError> {
    exponential_input(ctx, lambda, width)?;
    ctx.check_rational(x)?;
    let mean = rop(m, &integer(1), lambda, Divide)?;
    let variance = rop(m, &mean, &mean, Multiply)?;
    let (decay, density, survival) = if x.numerator() < &Integer::zero() {
        (None, point(m, integer(0))?, point(m, integer(1))?)
    } else {
        let arg = rop(m, lambda, x, Multiply)?;
        let scale = rop(m, lambda, &integer(1), Add)?;
        let target = rop(m, width, &scale, Divide)?;
        let decay = if let Some(w) = witness {
            let proof = w.decay.as_ref().ok_or(IntervalError::InvalidCertificate)?;
            check_decay(ctx, m, &arg, &target, proof)?;
            proof.clone()
        } else {
            decay_with_meter(ctx, m, &arg, &target)?
        };
        let density = scale_positive(m, &decay.interval, lambda)?;
        let survival = decay.interval.clone();
        (Some(decay), density, survival)
    };
    let cdf = complement(m, &survival)?;
    for value in [&density, &cdf, &survival] {
        admit_interval(ctx, value)?;
        require(width_at_most(m, value, width)?)?;
    }
    Ok(Exponential {
        decay,
        density,
        cdf,
        survival,
        mean,
        variance,
    })
}

pub fn exponential(
    ctx: &EvaluationContext,
    lambda: &Rational,
    x: &Rational,
    width: &Rational,
) -> Result<Exponential, IntervalError> {
    exponential_point(ctx, &mut Meter::new(ctx), lambda, x, width, None)
}

pub fn verify_exponential(
    ctx: &EvaluationContext,
    lambda: &Rational,
    x: &Rational,
    width: &Rational,
    proof: &Exponential,
) -> Result<(), IntervalError> {
    require(exponential_point(ctx, &mut Meter::new(ctx), lambda, x, width, Some(proof))? == *proof)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExponentialQuantile {
    Finite {
        log: Box<RangeLog>,
        interval: RationalInterval,
    },
    Infinite,
}

fn exponential_inverse(
    ctx: &EvaluationContext,
    m: &mut Meter,
    lambda: &Rational,
    p: &Rational,
    width: &Rational,
    witness: Option<&ExponentialQuantile>,
) -> Result<ExponentialQuantile, IntervalError> {
    exponential_input(ctx, lambda, width)?;
    probability(ctx, p)?;
    if *p == integer(1) {
        return Ok(ExponentialQuantile::Infinite);
    }
    let target = rop(m, width, lambda, Multiply)?;
    let arg = rop(m, &integer(1), p, Subtract)?;
    let log = if let Some(w) = witness {
        let ExponentialQuantile::Finite { log, .. } = w else {
            return Err(IntervalError::InvalidCertificate);
        };
        check_log(ctx, m, &arg, &target, log)?;
        log.clone()
    } else {
        Box::new(log_with_meter(ctx, m, &arg, &target)?)
    };
    let lo = rop(m, &(-log.interval.upper()), lambda, Divide)?;
    let hi = rop(m, &(-log.interval.lower()), lambda, Divide)?;
    let interval = interval(m, lo, hi)?;
    admit_interval(ctx, &interval)?;
    require(width_at_most(m, &interval, width)?)?;
    Ok(ExponentialQuantile::Finite { log, interval })
}

pub fn exponential_quantile(
    ctx: &EvaluationContext,
    lambda: &Rational,
    p: &Rational,
    width: &Rational,
) -> Result<ExponentialQuantile, IntervalError> {
    exponential_inverse(ctx, &mut Meter::new(ctx), lambda, p, width, None)
}

pub fn verify_exponential_quantile(
    ctx: &EvaluationContext,
    lambda: &Rational,
    p: &Rational,
    width: &Rational,
    proof: &ExponentialQuantile,
) -> Result<(), IntervalError> {
    require(
        exponential_inverse(ctx, &mut Meter::new(ctx), lambda, p, width, Some(proof))? == *proof,
    )
}

#[test]
fn uniform_and_exponential_boundaries() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let u = uniform(&c, &integer(2), &integer(6), &integer(3), &f(1, 2)).unwrap();
    assert_eq!(u.cdf, f(1, 4));
    assert_eq!(u.quantile, integer(4));
    assert_eq!(u.variance, f(4, 3));
    let width = f(1, 1000);
    let e = exponential(&c, &integer(2), &integer(0), &width).unwrap();
    assert_eq!(e.survival.lower(), &integer(1));
    assert_eq!(e.density.upper(), &integer(2));
    assert_eq!(
        exponential_quantile(&c, &integer(2), &integer(1), &width).unwrap(),
        ExponentialQuantile::Infinite
    );
    let mut d = decay(&c, &integer(5), &width).unwrap();
    verify_decay(&c, &integer(5), &width, &d).unwrap();
    assert!(
        compare(&mut Meter::new(&c), d.interval.lower(), &f(6, 1000)).unwrap() != Ordering::Less
    );
    d.small.degree += 1;
    assert!(verify_decay(&c, &integer(5), &width, &d).is_err());
    let l = range_log(&c, &f(1, 8), &width).unwrap();
    verify_range_log(&c, &f(1, 8), &width, &l).unwrap();
    assert!(
        compare(&mut Meter::new(&c), l.interval.upper(), &integer(-2)).unwrap() == Ordering::Less
    );
    assert!(exponential(&c, &integer(0), &integer(1), &width).is_err());
}
