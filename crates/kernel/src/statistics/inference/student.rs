//! Certified regularized incomplete beta for positive half-integer
//! shapes and central Student-t/F tails. Absolute, not relative, bounds.
use crate::certified_constants::{PiEnclosure, pi_with_meter, verify_pi_with_meter};
use crate::certified_interval::{
    IntervalError, RationalInterval, SqrtEnclosure, admit_interval, admit_width, compare, integer,
    interval, rational_abs, rop, sqrt_with_meter, verify_sqrt_with_meter, width_at_most,
};
use crate::integer_congruence::Meter;
use crate::{CheckedRationalOp::*, EvaluationContext};
use mathema::{Integer, Rational};
use std::cmp::Ordering;

pub mod inverse;
pub mod sample;

fn require(ok: bool) -> Result<(), IntervalError> {
    ok.then_some(()).ok_or(IntervalError::InvalidCertificate)
}

fn half(m: &mut Meter, n: i64) -> Result<Rational, IntervalError> {
    rop(m, &integer(n), &integer(2), Divide)
}

fn exact(m: &mut Meter, x: Rational) -> Result<RationalInterval, IntervalError> {
    interval(m, x.clone(), x)
}

fn complement(m: &mut Meter, x: &RationalInterval) -> Result<RationalInterval, IntervalError> {
    let lo = rop(m, &integer(1), x.upper(), Subtract)?;
    let hi = rop(m, &integer(1), x.lower(), Subtract)?;
    interval(m, lo, hi)
}

fn probability(ctx: &EvaluationContext, x: &Rational) -> Result<(), IntervalError> {
    ctx.check_rational(x)?;
    if x.numerator() < &Integer::zero() || x.numerator() > x.denominator() {
        return Err(IntervalError::Undefined);
    }
    Ok(())
}

fn shape(a: u32) -> Result<(), IntervalError> {
    if a == 0 {
        return Err(IntervalError::Undefined);
    }
    if a > 32 {
        return Err(IntervalError::UnsupportedDomain);
    }
    Ok(())
}

/// B(a,b) = coefficient times pi iff both shapes are nonintegral
/// half-integers. Start with B(1,1), B(1/2,1), B(1/2,1/2).
fn normalization(m: &mut Meter, a: u32, b: u32) -> Result<(Rational, bool), IntervalError> {
    let mut i = if a.is_multiple_of(2) { 2 } else { 1 };
    let mut j = if b.is_multiple_of(2) { 2 } else { 1 };
    let has_pi = i == 1 && j == 1;
    let mut value = integer(if i == j { 1 } else { 2 });
    while i < a {
        let t = rop(m, &value, &integer(i64::from(i)), Multiply)?;
        value = rop(m, &t, &integer(i64::from(i + j)), Divide)?;
        i += 2;
    }
    while j < b {
        let t = rop(m, &value, &integer(i64::from(j)), Multiply)?;
        value = rop(m, &t, &integer(i64::from(i + j)), Divide)?;
        j += 2;
    }
    let a = half(m, i64::from(a))?;
    Ok((rop(m, &value, &a, Multiply)?, has_pi))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series {
    pub last: u32,
    pub sum: Rational,
    pub tail: Rational,
}

fn next_term(
    m: &mut Meter,
    a: u32,
    b: u32,
    x: &Rational,
    n: u32,
    term: &Rational,
) -> Result<Rational, IntervalError> {
    let i = i64::from(n);
    let v = rop(m, term, x, Multiply)?;
    let v = rop(m, &v, &integer(i64::from(a) + 2 * i), Multiply)?;
    let v = rop(m, &v, &integer(i64::from(a) + 2 * i + 2), Divide)?;
    let v = rop(m, &v, &integer(2 * i + 2 - i64::from(b)), Multiply)?;
    rop(m, &v, &integer(2 * i + 2), Divide)
}

fn sum_series(
    m: &mut Meter,
    a: u32,
    b: u32,
    x: &Rational,
    target: &Rational,
    last: Option<u32>,
) -> Result<Series, IntervalError> {
    if last.is_some_and(|n| n > 512) {
        return Err(IntervalError::InvalidCertificate);
    }
    let mut term = integer(1);
    let mut sum = integer(0);
    for n in 0..=512 {
        sum = rop(m, &sum, &term, Add)?;
        let next = next_term(m, a, b, x, n, &term)?;
        // For all k>=n+1 with n>=b, both |(a+k)/(a+k+1)|
        // and |(1-b+k)/(k+1)| are <=1. Here x<=1/2.
        let tail = if next.numerator().is_zero() {
            Some(integer(0))
        } else if n >= b {
            Some(rop(m, &rational_abs(&next), &integer(2), Multiply)?)
        } else {
            None
        };
        if let Some(bound) = tail {
            let narrow = compare(m, &bound, target)? != Ordering::Greater;
            if narrow && last.is_none_or(|k| k == n) {
                return Ok(Series {
                    last: n,
                    sum,
                    tail: bound,
                });
            }
        }
        if last == Some(n) {
            return Err(IntervalError::InvalidCertificate);
        }
        term = next;
    }
    Err(IntervalError::TermLimit)
}

fn precision(m: &mut Meter, width: &Rational) -> Result<u32, IntervalError> {
    let mut step = integer(1);
    for p in 1..=256 {
        step = rop(m, &step, &integer(2), Divide)?;
        if compare(m, &step, width)? != Ordering::Greater {
            return Ok(p);
        }
    }
    Err(IntervalError::InvalidPrecision)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    pub series: Series,
    pub root: Option<SqrtEnclosure>,
    pub pi: Option<PiEnclosure>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beta {
    pub cdf: RationalInterval,
    pub survival: RationalInterval,
    /// Absent only at exact endpoints and symmetric midpoint.
    pub witness: Option<Box<Witness>>,
}

struct Direct {
    value: RationalInterval,
    witness: Box<Witness>,
}

fn admit_pi(ctx: &EvaluationContext, proof: &PiEnclosure) -> Result<(), IntervalError> {
    admit_interval(ctx, &proof.interval)?;
    for x in [
        &proof.atan_one_fifth.partial_sum,
        &proof.atan_one_fifth.next_term,
        &proof.atan_one_over_239.partial_sum,
        &proof.atan_one_over_239.next_term,
    ] {
        ctx.check_rational(x)?;
    }
    Ok(())
}

fn direct(
    ctx: &EvaluationContext,
    m: &mut Meter,
    a: u32,
    b: u32,
    x: &Rational,
    width: &Rational,
    supplied: Option<&Witness>,
) -> Result<Direct, IntervalError> {
    let (denom, has_pi) = normalization(m, a, b)?;
    let scaled_width = rop(m, width, &denom, Multiply)?;
    let target = rop(m, &scaled_width, &integer(16), Divide)?;
    let series = sum_series(m, a, b, x, &target, supplied.map(|p| p.series.last))?;
    if let Some(p) = supplied {
        ctx.check_rational(&p.series.sum)?;
        ctx.check_rational(&p.series.tail)?;
        require(p.series == series)?;
    }
    let lower = rop(m, &series.sum, &series.tail, Subtract)?;
    let upper = rop(m, &series.sum, &series.tail, Add)?;
    let lower = if lower.numerator() < &Integer::zero() {
        integer(0)
    } else {
        lower
    };
    require(upper.numerator() > &Integer::zero())?;
    let magnitude = rop(m, &upper, &integer(1), Add)?;
    let function_width = rop(m, &target, &magnitude, Divide)?;
    let mut power = integer(1);
    for _ in 0..a / 2 {
        power = rop(m, &power, x, Multiply)?;
    }
    let root = if !a.is_multiple_of(2) {
        let p = precision(m, &function_width)?;
        if let Some(w) = supplied {
            let proof = w.root.as_ref().ok_or(IntervalError::InvalidCertificate)?;
            verify_sqrt_with_meter(ctx, x, p, proof, m)?;
            Some(proof.clone())
        } else {
            Some(sqrt_with_meter(ctx, x, p, m)?)
        }
    } else {
        require(supplied.is_none_or(|p| p.root.is_none()))?;
        None
    };
    let (pl, pu) = if let Some(r) = &root {
        (
            rop(m, &power, r.interval.lower(), Multiply)?,
            rop(m, &power, r.interval.upper(), Multiply)?,
        )
    } else {
        (power.clone(), power)
    };
    let pi = if has_pi {
        if let Some(w) = supplied {
            let proof = w.pi.as_ref().ok_or(IntervalError::InvalidCertificate)?;
            admit_pi(ctx, proof)?;
            verify_pi_with_meter(m, &function_width, proof)?;
            Some(proof.clone())
        } else {
            Some(pi_with_meter(ctx, &function_width, m)?)
        }
    } else {
        require(supplied.is_none_or(|p| p.pi.is_none()))?;
        None
    };
    let (dl, du) = if let Some(p) = &pi {
        (
            rop(m, &denom, p.interval.lower(), Multiply)?,
            rop(m, &denom, p.interval.upper(), Multiply)?,
        )
    } else {
        (denom.clone(), denom)
    };
    require(dl.numerator() > &Integer::zero())?;
    let lo = rop(m, &pl, &lower, Multiply)?;
    let hi = rop(m, &pu, &upper, Multiply)?;
    let lo = rop(m, &lo, &du, Divide)?;
    let hi = rop(m, &hi, &dl, Divide)?;
    let hi = if hi.numerator() > hi.denominator() {
        integer(1)
    } else {
        hi
    };
    let value = interval(m, lo, hi)?;
    admit_interval(ctx, &value)?;
    if !width_at_most(m, &value, width)? {
        return Err(IntervalError::InvalidPrecision);
    }
    Ok(Direct {
        value,
        witness: Box::new(Witness { series, root, pi }),
    })
}

fn beta_with_meter(
    ctx: &EvaluationContext,
    m: &mut Meter,
    a: u32,
    b: u32,
    x: &Rational,
    width: &Rational,
    proof: Option<&Beta>,
) -> Result<Beta, IntervalError> {
    shape(a)?;
    shape(b)?;
    probability(ctx, x)?;
    admit_width(ctx, width)?;
    let midpoint = half(m, 1)?;
    let (cdf, survival, witness) =
        if *x == integer(0) || *x == integer(1) || (a == b && *x == midpoint) {
            let cdf = exact(m, x.clone())?;
            let survival = complement(m, &cdf)?;
            (cdf, survival, None)
        } else {
            let reflected = compare(m, x, &midpoint)? == Ordering::Greater;
            let (aa, bb, xx) = if reflected {
                (b, a, rop(m, &integer(1), x, Subtract)?)
            } else {
                (a, b, x.clone())
            };
            let supplied = if let Some(p) = proof {
                Some(
                    p.witness
                        .as_deref()
                        .ok_or(IntervalError::InvalidCertificate)?,
                )
            } else {
                None
            };
            let d = direct(ctx, m, aa, bb, &xx, width, supplied)?;
            let other = complement(m, &d.value)?;
            if reflected {
                (other, d.value, Some(d.witness))
            } else {
                (d.value, other, Some(d.witness))
            }
        };
    let result = Beta {
        cdf,
        survival,
        witness,
    };
    if let Some(p) = proof {
        admit_interval(ctx, &p.cdf)?;
        admit_interval(ctx, &p.survival)?;
        require(*p == result)?;
    }
    Ok(result)
}

/// Shapes are encoded as twice the shape (1 means 1/2).
pub fn regularized_beta(
    ctx: &EvaluationContext,
    twice_a: u32,
    twice_b: u32,
    x: &Rational,
    width: &Rational,
) -> Result<Beta, IntervalError> {
    beta_with_meter(ctx, &mut Meter::new(ctx), twice_a, twice_b, x, width, None)
}

pub fn verify_beta(
    ctx: &EvaluationContext,
    twice_a: u32,
    twice_b: u32,
    x: &Rational,
    width: &Rational,
    proof: &Beta,
) -> Result<(), IntervalError> {
    beta_with_meter(
        ctx,
        &mut Meter::new(ctx),
        twice_a,
        twice_b,
        x,
        width,
        Some(proof),
    )?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Student {
    pub beta: Beta,
    pub cdf: RationalInterval,
    pub survival: RationalInterval,
}

fn degrees(n: u32) -> Result<(), IntervalError> {
    if n == 0 {
        return Err(IntervalError::Undefined);
    }
    if n > 16 {
        return Err(IntervalError::UnsupportedDomain);
    }
    Ok(())
}

fn student_with_meter(
    ctx: &EvaluationContext,
    m: &mut Meter,
    df: u32,
    negative: bool,
    square: &Rational,
    width: &Rational,
    proof: Option<&Student>,
) -> Result<Student, IntervalError> {
    degrees(df)?;
    ctx.check_rational(square)?;
    admit_width(ctx, width)?;
    if square.numerator() < &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    if compare(m, square, &integer(16384))? == Ordering::Greater {
        return Err(IntervalError::UnsupportedDomain);
    }
    let nu = integer(i64::from(df));
    let denom = rop(m, &nu, square, Add)?;
    let x = rop(m, &nu, &denom, Divide)?;
    let beta = beta_with_meter(ctx, m, df, 1, &x, width, proof.map(|p| &p.beta))?;
    let lo = rop(m, beta.cdf.lower(), &integer(2), Divide)?;
    let hi = rop(m, beta.cdf.upper(), &integer(2), Divide)?;
    let tail = interval(m, lo, hi)?;
    let other = complement(m, &tail)?;
    let (cdf, survival) = if negative {
        (tail, other)
    } else {
        (other, tail)
    };
    let result = Student {
        beta,
        cdf,
        survival,
    };
    if let Some(p) = proof {
        require(result == *p)?;
    }
    Ok(result)
}

/// A signed statistic specified by its exact square, including radicals.
pub fn student_squared(
    ctx: &EvaluationContext,
    df: u32,
    negative: bool,
    square: &Rational,
    width: &Rational,
) -> Result<Student, IntervalError> {
    student_with_meter(ctx, &mut Meter::new(ctx), df, negative, square, width, None)
}

pub fn verify_student(
    ctx: &EvaluationContext,
    df: u32,
    negative: bool,
    square: &Rational,
    width: &Rational,
    proof: &Student,
) -> Result<(), IntervalError> {
    student_with_meter(
        ctx,
        &mut Meter::new(ctx),
        df,
        negative,
        square,
        width,
        Some(proof),
    )?;
    Ok(())
}

fn f_with_meter(
    ctx: &EvaluationContext,
    m: &mut Meter,
    d1: u32,
    d2: u32,
    x: &Rational,
    width: &Rational,
    proof: Option<&Beta>,
) -> Result<Beta, IntervalError> {
    degrees(d1)?;
    degrees(d2)?;
    ctx.check_rational(x)?;
    let arg = if x.numerator() <= &Integer::zero() {
        integer(0)
    } else {
        if compare(m, x, &integer(128))? == Ordering::Greater {
            return Err(IntervalError::UnsupportedDomain);
        }
        let num = rop(m, x, &integer(i64::from(d1)), Multiply)?;
        let denom = rop(m, &num, &integer(i64::from(d2)), Add)?;
        rop(m, &num, &denom, Divide)?
    };
    beta_with_meter(ctx, m, d1, d2, &arg, width, proof)
}

pub fn fisher_f(
    ctx: &EvaluationContext,
    d1: u32,
    d2: u32,
    x: &Rational,
    width: &Rational,
) -> Result<Beta, IntervalError> {
    f_with_meter(ctx, &mut Meter::new(ctx), d1, d2, x, width, None)
}

pub fn verify_fisher_f(
    ctx: &EvaluationContext,
    d1: u32,
    d2: u32,
    x: &Rational,
    width: &Rational,
    proof: &Beta,
) -> Result<(), IntervalError> {
    f_with_meter(ctx, &mut Meter::new(ctx), d1, d2, x, width, Some(proof))?;
    Ok(())
}

#[test]
fn beta_polynomial_and_central_tails() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let width = f(1, 1000);
    let mut b = regularized_beta(&c, 2, 4, &f(1, 4), &width).unwrap();
    assert_eq!(b.cdf.lower(), &f(7, 16));
    assert_eq!(b.cdf.upper(), &f(7, 16));
    verify_beta(&c, 2, 4, &f(1, 4), &width, &b).unwrap();
    b.witness.as_mut().unwrap().series.sum = integer(99);
    assert!(verify_beta(&c, 2, 4, &f(1, 4), &width, &b).is_err());
    let t = student_squared(&c, 1, false, &integer(1), &width).unwrap();
    assert_eq!(t.cdf.lower(), &f(3, 4));
    let f22 = fisher_f(&c, 2, 2, &integer(3), &width).unwrap();
    assert_eq!(f22.cdf.upper(), &f(3, 4));
    let a = regularized_beta(&c, 1, 1, &f(1, 4), &width).unwrap();
    let z = f(1, 3);
    let mut m = Meter::new(&c);
    assert!(compare(&mut m, a.cdf.lower(), &z).unwrap() != Ordering::Greater);
    assert!(compare(&mut m, a.cdf.upper(), &z).unwrap() != Ordering::Less);
    verify_beta(&c, 1, 1, &f(1, 4), &width, &a).unwrap();
    assert!(regularized_beta(&c, 0, 1, &f(1, 4), &width).is_err());
}
