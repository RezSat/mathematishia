//! Certified standard normal CDF and survival on rational |z| <= 4.
use std::cmp::Ordering;

use crate::certified_constants::{pi_with_meter, verify_pi_with_meter};
use crate::certified_interval::{
    admit_interval, admit_width, compare, integer, interval, rational_abs, rop, sqrt_with_meter,
    verify_sqrt_with_meter, width_at_most,
};
use crate::integer_congruence::Meter;
use crate::{
    CheckedRationalOp::*, EvaluationContext, IntervalError, PiEnclosure, RationalInterval,
    SqrtEnclosure,
};
use mathema::Rational;

pub mod inverse;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Normalization {
    pub pi: PiEnclosure,
    pub lower_sqrt: SqrtEnclosure,
    pub upper_sqrt: SqrtEnclosure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalEnclosure {
    pub terms: u32,
    pub partial_sum: Rational,
    pub next_term: Rational,
    /// Absent only at zero, where symmetry gives an exact half.
    pub normalization: Option<Box<Normalization>>,
    pub cdf: RationalInterval,
    pub survival: RationalInterval,
}

fn require(ok: bool) -> Result<(), IntervalError> {
    ok.then_some(()).ok_or(IntervalError::InvalidCertificate)
}

fn setup(
    ctx: &EvaluationContext,
    m: &mut Meter,
    z: &Rational,
    width: &Rational,
) -> Result<Rational, IntervalError> {
    ctx.check_rational(z)?;
    admit_width(ctx, width)?;
    let x = rational_abs(z);
    if compare(m, &x, &integer(4))? == Ordering::Greater {
        return Err(IntervalError::UnsupportedDomain);
    }
    Ok(x)
}

fn next(
    m: &mut Meter,
    term: &Rational,
    square: &Rational,
    k: u32,
) -> Result<Rational, IntervalError> {
    let k = i64::from(k);
    let a = rop(m, term, square, Multiply)?;
    let b = rop(m, &a, &integer(2 * k + 1), Multiply)?;
    Ok(-rop(m, &b, &integer(2 * (k + 1) * (2 * k + 3)), Divide)?)
}

fn precision(m: &mut Meter, width: &Rational) -> Result<u32, IntervalError> {
    let mut unit = integer(1);
    for p in 1..=256 {
        unit = rop(m, &unit, &integer(2), Divide)?;
        if compare(m, &unit, width)? != Ordering::Greater {
            return Ok(p);
        }
    }
    Err(IntervalError::InvalidPrecision)
}

fn normalization(
    ctx: &EvaluationContext,
    m: &mut Meter,
    target: &Rational,
) -> Result<Normalization, IntervalError> {
    let p = precision(m, target)?;
    let pi = pi_with_meter(ctx, target, m)?;
    let a = rop(m, pi.interval.lower(), &integer(2), Multiply)?;
    let b = rop(m, pi.interval.upper(), &integer(2), Multiply)?;
    Ok(Normalization {
        pi,
        lower_sqrt: sqrt_with_meter(ctx, &a, p, m)?,
        upper_sqrt: sqrt_with_meter(ctx, &b, p, m)?,
    })
}

fn check_normalization(
    ctx: &EvaluationContext,
    m: &mut Meter,
    target: &Rational,
    evidence: &Normalization,
) -> Result<(), IntervalError> {
    let p = precision(m, target)?;
    admit_interval(ctx, &evidence.pi.interval)?;
    for value in [
        &evidence.pi.atan_one_fifth.partial_sum,
        &evidence.pi.atan_one_fifth.next_term,
        &evidence.pi.atan_one_over_239.partial_sum,
        &evidence.pi.atan_one_over_239.next_term,
    ] {
        ctx.check_rational(value)?;
    }
    verify_pi_with_meter(m, target, &evidence.pi)?;
    let a = rop(m, evidence.pi.interval.lower(), &integer(2), Multiply)?;
    let b = rop(m, evidence.pi.interval.upper(), &integer(2), Multiply)?;
    verify_sqrt_with_meter(ctx, &a, p, &evidence.lower_sqrt, m)?;
    verify_sqrt_with_meter(ctx, &b, p, &evidence.upper_sqrt, m)
}

fn reflected(m: &mut Meter, value: &RationalInterval) -> Result<RationalInterval, IntervalError> {
    let lower = rop(m, &integer(1), value.upper(), Subtract)?;
    let upper = rop(m, &integer(1), value.lower(), Subtract)?;
    interval(m, lower, upper)
}

fn bounds(
    m: &mut Meter,
    x: &Rational,
    negative: bool,
    sum: &Rational,
    term: &Rational,
    norm: &Normalization,
) -> Result<(RationalInterval, RationalInterval), IntervalError> {
    // Once k>=8, |t_(k+1)/t_k| <= 8/(k+1) < 1. Adjacent
    // partial sums enclose the integral. Also 0<= integral <= x.
    let adjacent = rop(m, sum, term, Add)?;
    let (mut low, mut high) =
        if term.numerator().is_zero() || compare(m, sum, &adjacent)? != Ordering::Greater {
            (sum.clone(), adjacent)
        } else {
            (adjacent, sum.clone())
        };
    if compare(m, &low, &integer(0))? == Ordering::Less {
        low = integer(0);
    }
    if compare(m, &high, x)? == Ordering::Greater {
        high = x.clone();
    }
    require(compare(m, &low, &high)? != Ordering::Greater)?;
    let d_low = norm.lower_sqrt.interval.lower();
    let d_high = norm.upper_sqrt.interval.upper();
    require(compare(m, d_low, &integer(0))? == Ordering::Greater)?;
    let lo = rop(m, &low, d_high, Divide)?;
    let hi = rop(m, &high, d_low, Divide)?;
    let half = rop(m, &integer(1), &integer(2), Divide)?;
    let lower = rop(m, &half, &lo, Add)?;
    let mut upper = rop(m, &half, &hi, Add)?;
    if compare(m, &upper, &integer(1))? == Ordering::Greater {
        upper = integer(1);
    }
    let positive = interval(m, lower, upper)?;
    let complement = reflected(m, &positive)?;
    Ok(if negative {
        (complement, positive)
    } else {
        (positive, complement)
    })
}

fn at_zero(m: &mut Meter) -> Result<NormalEnclosure, IntervalError> {
    let half = rop(m, &integer(1), &integer(2), Divide)?;
    let exact = interval(m, half.clone(), half)?;
    Ok(NormalEnclosure {
        terms: 0,
        partial_sum: integer(0),
        next_term: integer(0),
        normalization: None,
        cdf: exact.clone(),
        survival: exact,
    })
}

fn check(
    ctx: &EvaluationContext,
    m: &mut Meter,
    z: &Rational,
    x: &Rational,
    width: &Rational,
    evidence: &NormalEnclosure,
) -> Result<(), IntervalError> {
    admit_interval(ctx, &evidence.cdf)?;
    admit_interval(ctx, &evidence.survival)?;
    ctx.check_rational(&evidence.partial_sum)?;
    ctx.check_rational(&evidence.next_term)?;
    if x.numerator().is_zero() {
        return require(*evidence == at_zero(m)?);
    }
    require((8..=256).contains(&evidence.terms))?;
    let target = rop(m, width, &integer(16), Divide)?;
    let norm = evidence
        .normalization
        .as_ref()
        .ok_or(IntervalError::InvalidCertificate)?;
    check_normalization(ctx, m, &target, norm)?;
    let square = rop(m, x, x, Multiply)?;
    let mut sum = integer(0);
    let mut term = x.clone();
    for k in 0..evidence.terms {
        sum = rop(m, &sum, &term, Add)?;
        term = next(m, &term, &square, k)?;
    }
    require(sum == evidence.partial_sum && term == evidence.next_term)?;
    let (cdf, survival) = bounds(
        m,
        x,
        z.numerator() < &mathema::Integer::zero(),
        &sum,
        &term,
        norm,
    )?;
    require(cdf == evidence.cdf && survival == evidence.survival)?;
    require(width_at_most(m, &cdf, width)?)
}

/// Exact rational enclosures, not a rounded decimal evaluation.
pub fn normal_cdf(
    ctx: &EvaluationContext,
    z: &Rational,
    width: &Rational,
) -> Result<NormalEnclosure, IntervalError> {
    normal_with_meter(ctx, z, width, &mut Meter::new(ctx))
}

fn normal_with_meter(
    ctx: &EvaluationContext,
    z: &Rational,
    width: &Rational,
    m: &mut Meter,
) -> Result<NormalEnclosure, IntervalError> {
    let x = setup(ctx, m, z, width)?;
    if x.numerator().is_zero() {
        let result = at_zero(m)?;
        check(ctx, m, z, &x, width, &result)?;
        return Ok(result);
    }
    let target = rop(m, width, &integer(16), Divide)?;
    let norm = normalization(ctx, m, &target)?;
    let square = rop(m, &x, &x, Multiply)?;
    let mut sum = integer(0);
    let mut term = x.clone();
    for k in 0..256 {
        sum = rop(m, &sum, &term, Add)?;
        term = next(m, &term, &square, k)?;
        if k >= 7 && compare(m, &rational_abs(&term), &target)? != Ordering::Greater {
            let (cdf, survival) = bounds(
                m,
                &x,
                z.numerator() < &mathema::Integer::zero(),
                &sum,
                &term,
                &norm,
            )?;
            if width_at_most(m, &cdf, width)? {
                let result = NormalEnclosure {
                    terms: k + 1,
                    partial_sum: sum,
                    next_term: term,
                    normalization: Some(Box::new(norm)),
                    cdf,
                    survival,
                };
                check(ctx, m, z, &x, width, &result)?;
                return Ok(result);
            }
        }
    }
    Err(IntervalError::TermLimit)
}

pub fn verify_normal_cdf(
    ctx: &EvaluationContext,
    z: &Rational,
    width: &Rational,
    evidence: &NormalEnclosure,
) -> Result<(), IntervalError> {
    let mut m = Meter::new(ctx);
    let x = setup(ctx, &mut m, z, width)?;
    check(ctx, &mut m, z, &x, width, evidence)
}

#[test]
fn symmetry_and_nonzero_tail() {
    let c = EvaluationContext::default();
    let frac = |a: i32, b: i32| Rational::new(a.into(), b.into()).unwrap();
    let width = frac(1, 100000);
    let zero = normal_cdf(&c, &integer(0), &width).unwrap();
    assert_eq!(zero.cdf.lower(), &frac(1, 2));
    let mut a = normal_cdf(&c, &integer(1), &width).unwrap();
    let b = normal_cdf(&c, &integer(-1), &width).unwrap();
    assert_eq!(a.cdf, b.survival);
    assert_eq!(a.survival, b.cdf);
    let mut m = Meter::new(&c);
    assert_eq!(
        compare(&mut m, a.cdf.lower(), &frac(8413, 10000)).unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        compare(&mut m, a.cdf.upper(), &frac(8414, 10000)).unwrap(),
        Ordering::Less
    );
    let tail = normal_cdf(&c, &integer(4), &width).unwrap();
    assert!(!tail.survival.lower().numerator().is_zero());
    a.next_term = integer(0);
    assert!(verify_normal_cdf(&c, &integer(1), &width, &a).is_err());
    assert!(normal_cdf(&c, &integer(5), &width).is_err());
}
