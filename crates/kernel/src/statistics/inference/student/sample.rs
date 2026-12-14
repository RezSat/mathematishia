//! Model-qualified sample t statistics. Welch degrees of freedom
//! are never rounded; unsupported tails stay absent.
use super::*;

pub mod confidence;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alternative {
    Less,
    Greater,
    TwoSided,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Reject,
    DoNotReject,
    Unresolved,
}

#[derive(Clone, Copy, Debug)]
pub enum Samples<'a> {
    /// iid normal observations.
    One(&'a [Rational]),
    /// iid normal within-pair differences.
    Paired(&'a [Rational], &'a [Rational]),
    /// Independent normal samples with common variance.
    Pooled(&'a [Rational], &'a [Rational]),
    /// Independent normal samples, Welch-Satterthwaite reference.
    Welch(&'a [Rational], &'a [Rational]),
}

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub samples: Samples<'a>,
    pub null: &'a Rational,
    pub alternative: Alternative,
    pub alpha: &'a Rational,
    pub width: &'a Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inference {
    /// Signed t = numerator / sqrt(se_squared).
    pub numerator: Rational,
    pub se_squared: Rational,
    pub degrees: Rational,
    pub approximate_reference: bool,
    pub tail: Option<Box<Student>>,
    pub p_value: Option<RationalInterval>,
    pub decision: Option<Decision>,
}

fn admit_sample(ctx: &EvaluationContext, data: &[Rational]) -> Result<(), IntervalError> {
    if data.len() < 2 {
        return Err(IntervalError::Undefined);
    }
    if data.len() > 4096 {
        return Err(IntervalError::UnsupportedDomain);
    }
    for x in data {
        ctx.check_rational(x)?;
    }
    Ok(())
}

fn moments(
    ctx: &EvaluationContext,
    m: &mut Meter,
    data: &[Rational],
) -> Result<(Rational, Rational), IntervalError> {
    admit_sample(ctx, data)?;
    let mut sum = integer(0);
    for x in data {
        sum = rop(m, &sum, x, Add)?;
    }
    let mean = rop(m, &sum, &integer(data.len() as i64), Divide)?;
    let mut squared = integer(0);
    for x in data {
        let delta = rop(m, x, &mean, Subtract)?;
        let v = rop(m, &delta, &delta, Multiply)?;
        squared = rop(m, &squared, &v, Add)?;
    }
    let variance = rop(m, &squared, &integer(data.len() as i64 - 1), Divide)?;
    Ok((mean, variance))
}

fn one(
    ctx: &EvaluationContext,
    m: &mut Meter,
    data: &[Rational],
) -> Result<(Rational, Rational, Rational), IntervalError> {
    let (mean, variance) = moments(ctx, m, data)?;
    let se = rop(m, &variance, &integer(data.len() as i64), Divide)?;
    Ok((mean, se, integer(data.len() as i64 - 1)))
}

fn two(
    ctx: &EvaluationContext,
    m: &mut Meter,
    left: &[Rational],
    right: &[Rational],
    welch: bool,
) -> Result<(Rational, Rational, Rational), IntervalError> {
    let (ml, vl) = moments(ctx, m, left)?;
    let (mr, vr) = moments(ctx, m, right)?;
    let n = left.len() as i64;
    let k = right.len() as i64;
    let estimate = rop(m, &ml, &mr, Subtract)?;
    let (se, df) = if welch {
        let l = rop(m, &vl, &integer(n), Divide)?;
        let r = rop(m, &vr, &integer(k), Divide)?;
        let se = rop(m, &l, &r, Add)?;
        if se == integer(0) {
            return Err(IntervalError::Undefined);
        }
        let a = rop(m, &l, &l, Multiply)?;
        let a = rop(m, &a, &integer(n - 1), Divide)?;
        let b = rop(m, &r, &r, Multiply)?;
        let b = rop(m, &b, &integer(k - 1), Divide)?;
        let denom = rop(m, &a, &b, Add)?;
        let num = rop(m, &se, &se, Multiply)?;
        (se, rop(m, &num, &denom, Divide)?)
    } else {
        let df = integer(n + k - 2);
        let a = rop(m, &vl, &integer(n - 1), Multiply)?;
        let b = rop(m, &vr, &integer(k - 1), Multiply)?;
        let sum = rop(m, &a, &b, Add)?;
        let pooled = rop(m, &sum, &df, Divide)?;
        let a = rop(m, &pooled, &integer(n), Divide)?;
        let b = rop(m, &pooled, &integer(k), Divide)?;
        (rop(m, &a, &b, Add)?, df)
    };
    Ok((estimate, se, df))
}

fn p_from_tail(
    m: &mut Meter,
    tail: &Student,
    alternative: Alternative,
    negative: bool,
) -> Result<RationalInterval, IntervalError> {
    match alternative {
        Alternative::Less => Ok(tail.cdf.clone()),
        Alternative::Greater => Ok(tail.survival.clone()),
        Alternative::TwoSided => {
            let smaller = if negative { &tail.cdf } else { &tail.survival };
            let lo = rop(m, smaller.lower(), &integer(2), Multiply)?;
            let hi = rop(m, smaller.upper(), &integer(2), Multiply)?;
            interval(m, lo, hi)
        }
    }
}

fn sample_summary(
    ctx: &EvaluationContext,
    m: &mut Meter,
    samples: Samples<'_>,
) -> Result<(Rational, Rational, Rational), IntervalError> {
    let (estimate, se_squared, degrees) = match samples {
        Samples::One(data) => one(ctx, m, data)?,
        Samples::Paired(left, right) => {
            admit_sample(ctx, left)?;
            admit_sample(ctx, right)?;
            if left.len() != right.len() {
                return Err(IntervalError::Undefined);
            }
            let differences = left
                .iter()
                .zip(right)
                .map(|(l, r)| rop(m, l, r, Subtract))
                .collect::<Result<Vec<_>, _>>()?;
            one(ctx, m, &differences)?
        }
        Samples::Pooled(l, r) => two(ctx, m, l, r, false)?,
        Samples::Welch(l, r) => two(ctx, m, l, r, true)?,
    };
    if se_squared.numerator() <= &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    Ok((estimate, se_squared, degrees))
}

fn calculate(
    ctx: &EvaluationContext,
    m: &mut Meter,
    request: Request<'_>,
    proof: Option<&Inference>,
) -> Result<Inference, IntervalError> {
    ctx.check_rational(request.null)?;
    probability(ctx, request.alpha)?;
    admit_width(ctx, request.width)?;
    let approximate_reference = matches!(request.samples, Samples::Welch(..));
    let (estimate, se_squared, degrees) = sample_summary(ctx, m, request.samples)?;
    let numerator = rop(m, &estimate, request.null, Subtract)?;
    let negative = numerator.numerator() < &Integer::zero();
    let square = rop(m, &numerator, &numerator, Multiply)?;
    let square = rop(m, &square, &se_squared, Divide)?;
    let df = if degrees.denominator().is_one() {
        degrees
            .numerator()
            .try_i64()
            .filter(|n| (1..=16).contains(n))
            .map(|n| n as u32)
    } else {
        None
    };
    let supported_square = compare(m, &square, &integer(16384))? != Ordering::Greater;
    let (tail, p_value) = if numerator == integer(0) {
        let p = if request.alternative == Alternative::TwoSided {
            integer(1)
        } else {
            half(m, 1)?
        };
        (None, Some(exact(m, p)?))
    } else if let Some(df) = df.filter(|_| supported_square) {
        let width = if request.alternative == Alternative::TwoSided {
            rop(m, request.width, &integer(2), Divide)?
        } else {
            request.width.clone()
        };
        let supplied = if let Some(p) = proof {
            Some(p.tail.as_deref().ok_or(IntervalError::InvalidCertificate)?)
        } else {
            None
        };
        let tail = student_with_meter(ctx, m, df, negative, &square, &width, supplied)?;
        let p_value = p_from_tail(m, &tail, request.alternative, negative)?;
        require(width_at_most(m, &p_value, request.width)?)?;
        (Some(Box::new(tail)), Some(p_value))
    } else {
        (None, None)
    };
    let decision = if let Some(p) = &p_value {
        Some(
            if compare(m, p.upper(), request.alpha)? != Ordering::Greater {
                Decision::Reject
            } else if compare(m, p.lower(), request.alpha)? == Ordering::Greater {
                Decision::DoNotReject
            } else {
                Decision::Unresolved
            },
        )
    } else {
        None
    };
    let result = Inference {
        numerator,
        se_squared,
        degrees,
        approximate_reference,
        tail,
        p_value,
        decision,
    };
    if let Some(p) = proof {
        require(*p == result)?;
    }
    Ok(result)
}

pub fn infer(ctx: &EvaluationContext, request: Request<'_>) -> Result<Inference, IntervalError> {
    calculate(ctx, &mut Meter::new(ctx), request, None)
}

pub fn verify_inference(
    ctx: &EvaluationContext,
    request: Request<'_>,
    proof: &Inference,
) -> Result<(), IntervalError> {
    calculate(ctx, &mut Meter::new(ctx), request, Some(proof))?;
    Ok(())
}

#[test]
fn paired_pooled_and_fractional_welch() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let left = [integer(1), integer(2), integer(3)];
    let right = [integer(0), integer(0), integer(0)];
    let zero = integer(0);
    let alpha = f(1, 20);
    let width = f(1, 1000);
    let req = Request {
        samples: Samples::Paired(&left, &right),
        null: &zero,
        alternative: Alternative::TwoSided,
        alpha: &alpha,
        width: &width,
    };
    let mut v = infer(&c, req).unwrap();
    assert_eq!(v.numerator, integer(2));
    assert_eq!(v.se_squared, f(1, 3));
    assert_eq!(v.degrees, integer(2));
    assert!(v.p_value.is_some());
    verify_inference(&c, req, &v).unwrap();
    v.numerator = integer(3);
    assert!(verify_inference(&c, req, &v).is_err());
    let right = [integer(0), integer(2), integer(4)];
    let v = infer(
        &c,
        Request {
            samples: Samples::Welch(&left, &right),
            ..req
        },
    )
    .unwrap();
    assert_eq!(v.degrees, f(50, 17));
    assert!(v.approximate_reference);
    assert_eq!(v.p_value.unwrap().lower(), &integer(1));
    let nonzero = integer(1);
    let v = infer(
        &c,
        Request {
            samples: Samples::Welch(&left, &right),
            null: &nonzero,
            ..req
        },
    )
    .unwrap();
    assert_eq!(v.p_value, None);
    assert!(
        infer(
            &c,
            Request {
                samples: Samples::One(&[integer(1), integer(1)]),
                ..req
            }
        )
        .is_err()
    );
}
