//! Monotone inversion on certified finite brackets for beta and central t/F.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Law {
    Beta { twice_a: u32, twice_b: u32 },
    Student { df: u32 },
    Fisher { d1: u32, d2: u32 },
}

impl Law {
    fn validate(self) -> Result<(), IntervalError> {
        match self {
            Self::Beta { twice_a, twice_b } => {
                shape(twice_a)?;
                shape(twice_b)
            }
            Self::Student { df } => degrees(df),
            Self::Fisher { d1, d2 } => {
                degrees(d1)?;
                degrees(d2)
            }
        }
    }

    fn boundary(self, upper: bool) -> Quantile {
        match (self, upper) {
            (Self::Beta { .. }, true) => Quantile::SupportEndpoint(integer(1)),
            (Self::Student { .. }, false) => Quantile::NegativeInfinity,
            (_, true) => Quantile::PositiveInfinity,
            (_, false) => Quantile::SupportEndpoint(integer(0)),
        }
    }

    fn domain(self, m: &mut Meter, x: &Rational) -> Result<(), IntervalError> {
        let (lo, hi) = match self {
            Self::Beta { .. } => (0, 1),
            Self::Student { .. } => (-128, 128),
            Self::Fisher { .. } => (0, 128),
        };
        if compare(m, x, &integer(lo))? == Ordering::Less
            || compare(m, x, &integer(hi))? == Ordering::Greater
        {
            return Err(IntervalError::UnsupportedDomain);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tail {
    Beta(Box<Beta>),
    Student(Box<Student>),
}

impl Tail {
    fn cdf(&self) -> &RationalInterval {
        match self {
            Self::Beta(p) => &p.cdf,
            Self::Student(p) => &p.cdf,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub argument: Rational,
    pub evaluation_width: Rational,
    pub tail: Tail,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bracket {
    pub lower: Endpoint,
    pub upper: Endpoint,
    pub resolved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quantile {
    NegativeInfinity,
    PositiveInfinity,
    SupportEndpoint(Rational),
    Finite(Box<Bracket>),
}

fn evaluate(
    ctx: &EvaluationContext,
    m: &mut Meter,
    law: Law,
    x: &Rational,
    w: &Rational,
    supplied: Option<&Tail>,
) -> Result<Tail, IntervalError> {
    ctx.check_rational(x)?;
    admit_width(ctx, w)?;
    law.domain(m, x)?;
    let result = match law {
        Law::Student { df } => {
            let proof = match supplied {
                Some(Tail::Student(p)) => {
                    admit_interval(ctx, &p.cdf)?;
                    admit_interval(ctx, &p.survival)?;
                    Some(p.as_ref())
                }
                Some(_) => return Err(IntervalError::InvalidCertificate),
                None => None,
            };
            let square = rop(m, x, x, Multiply)?;
            let p = student_with_meter(
                ctx,
                m,
                df,
                x.numerator() < &Integer::zero(),
                &square,
                w,
                proof,
            )?;
            Tail::Student(Box::new(p))
        }
        other => {
            let proof = match supplied {
                Some(Tail::Beta(p)) => Some(p.as_ref()),
                Some(_) => return Err(IntervalError::InvalidCertificate),
                None => None,
            };
            let p = match other {
                Law::Beta { twice_a, twice_b } => {
                    beta_with_meter(ctx, m, twice_a, twice_b, x, w, proof)?
                }
                Law::Fisher { d1, d2 } => f_with_meter(ctx, m, d1, d2, x, w, proof)?,
                Law::Student { .. } => return Err(IntervalError::InvalidCertificate),
            };
            Tail::Beta(Box::new(p))
        }
    };
    Ok(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Below,
    Above,
    Equal,
    Overlap,
}

fn side(m: &mut Meter, q: &Rational, tail: &Tail) -> Result<Side, IntervalError> {
    let lo = compare(m, tail.cdf().lower(), q)?;
    let hi = compare(m, tail.cdf().upper(), q)?;
    Ok(if lo == Ordering::Equal && hi == Ordering::Equal {
        Side::Equal
    } else if hi != Ordering::Greater {
        Side::Below
    } else if lo != Ordering::Less {
        Side::Above
    } else {
        Side::Overlap
    })
}

fn probe(
    ctx: &EvaluationContext,
    m: &mut Meter,
    law: Law,
    x: &Rational,
    q: &Rational,
) -> Result<(Endpoint, Side), IntervalError> {
    let mut w = rop(m, &integer(1), &integer(1024), Divide)?;
    for i in 0..=16 {
        let tail = evaluate(ctx, m, law, x, &w, None)?;
        let s = side(m, q, &tail)?;
        if s != Side::Overlap || i == 16 {
            return Ok((
                Endpoint {
                    argument: x.clone(),
                    evaluation_width: w,
                    tail,
                },
                s,
            ));
        }
        w = rop(m, &w, &integer(2), Divide)?;
    }
    Err(IntervalError::TermLimit)
}

fn met(m: &mut Meter, a: &Endpoint, b: &Endpoint, w: &Rational) -> Result<bool, IntervalError> {
    let difference = rop(m, &b.argument, &a.argument, Subtract)?;
    require(difference.numerator() >= &Integer::zero())?;
    Ok(compare(m, &difference, w)? != Ordering::Greater)
}

fn finite(a: Endpoint, b: Endpoint, resolved: bool) -> Quantile {
    Quantile::Finite(Box::new(Bracket {
        lower: a,
        upper: b,
        resolved,
    }))
}

fn exact_root(e: Endpoint) -> Quantile {
    finite(e.clone(), e, true)
}

/// Positive density on the interior of each admitted support implies
/// strict monotonicity and uniqueness. A finite bracket proves existence
/// without relying on a floating-point quantile or equality by tolerance.
pub(super) fn quantile_with_meter(
    ctx: &EvaluationContext,
    m: &mut Meter,
    law: Law,
    p: &Rational,
    width: &Rational,
) -> Result<Quantile, IntervalError> {
    law.validate()?;
    probability(ctx, p)?;
    admit_width(ctx, width)?;
    if *p == integer(0) || *p == integer(1) {
        return Ok(law.boundary(*p == integer(1)));
    }
    let (zero, zero_side) = probe(ctx, m, law, &integer(0), p)?;
    if zero_side == Side::Equal {
        return Ok(exact_root(zero));
    }
    require(zero_side != Side::Overlap)?;
    let negative = zero_side == Side::Above;
    require(!negative || matches!(law, Law::Student { .. }))?;
    let mut near = zero;
    let mut bracket = None;
    let steps = if matches!(law, Law::Beta { .. }) {
        0
    } else {
        7
    };
    for k in 0..=steps {
        let step = 1_i64 << k;
        let x = integer(if negative { -step } else { step });
        let (far, s) = probe(ctx, m, law, &x, p)?;
        if s == Side::Equal {
            return Ok(exact_root(far));
        }
        match (negative, s) {
            (true, Side::Below) => {
                bracket = Some((far, near));
                break;
            }
            (false, Side::Above) => {
                bracket = Some((near, far));
                break;
            }
            (true, Side::Above) | (false, Side::Below) => near = far,
            (_, Side::Overlap) => {
                // An overlapping point is not a certified bracket end.
                // Continue expansion without replacing the known end.
            }
            _ => return Err(IntervalError::InvalidCertificate),
        }
    }
    let (mut lo, mut hi) = bracket.ok_or(IntervalError::UnsupportedDomain)?;
    for _ in 0..128 {
        if met(m, &lo, &hi, width)? {
            return Ok(finite(lo, hi, true));
        }
        let sum = rop(m, &lo.argument, &hi.argument, Add)?;
        let mid = rop(m, &sum, &integer(2), Divide)?;
        let (at, s) = match probe(ctx, m, law, &mid, p) {
            Ok(pair) => pair,
            Err(IntervalError::InvalidPrecision | IntervalError::TermLimit) => {
                return Ok(finite(lo, hi, false));
            }
            Err(e) => return Err(e),
        };
        match s {
            Side::Below => lo = at,
            Side::Above => hi = at,
            Side::Equal => return Ok(exact_root(at)),
            Side::Overlap => return Ok(finite(lo, hi, false)),
        }
    }
    let resolved = met(m, &lo, &hi, width)?;
    Ok(finite(lo, hi, resolved))
}

pub fn quantile(
    ctx: &EvaluationContext,
    law: Law,
    p: &Rational,
    width: &Rational,
) -> Result<Quantile, IntervalError> {
    quantile_with_meter(ctx, &mut Meter::new(ctx), law, p, width)
}

pub(super) fn check_quantile(
    ctx: &EvaluationContext,
    m: &mut Meter,
    law: Law,
    p: &Rational,
    width: &Rational,
    proof: &Quantile,
) -> Result<(), IntervalError> {
    law.validate()?;
    probability(ctx, p)?;
    admit_width(ctx, width)?;
    if *p == integer(0) || *p == integer(1) {
        return require(*proof == law.boundary(*p == integer(1)));
    }
    let Quantile::Finite(b) = proof else {
        return Err(IntervalError::InvalidCertificate);
    };
    for e in [&b.lower, &b.upper] {
        evaluate(ctx, m, law, &e.argument, &e.evaluation_width, Some(&e.tail))?;
    }
    require(matches!(
        side(m, p, &b.lower.tail)?,
        Side::Below | Side::Equal
    ))?;
    require(matches!(
        side(m, p, &b.upper.tail)?,
        Side::Above | Side::Equal
    ))?;
    require(met(m, &b.lower, &b.upper, width)? == b.resolved)
}

pub fn verify_quantile(
    ctx: &EvaluationContext,
    law: Law,
    p: &Rational,
    width: &Rational,
    proof: &Quantile,
) -> Result<(), IntervalError> {
    check_quantile(ctx, &mut Meter::new(ctx), law, p, width, proof)
}

#[test]
fn exact_quantiles_and_boundary() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let p = f(3, 4);
    let w = f(1, 8);
    for (law, expected) in [
        (Law::Student { df: 1 }, integer(1)),
        (Law::Fisher { d1: 2, d2: 2 }, integer(3)),
        (
            Law::Beta {
                twice_a: 2,
                twice_b: 2,
            },
            p.clone(),
        ),
    ] {
        let mut result = quantile(&c, law, &p, &w).unwrap();
        verify_quantile(&c, law, &p, &w, &result).unwrap();
        let Quantile::Finite(b) = &mut result else {
            panic!("finite quantile");
        };
        assert!(b.resolved);
        let mut m = Meter::new(&c);
        assert!(compare(&mut m, &b.lower.argument, &expected).unwrap() != Ordering::Greater);
        assert!(compare(&mut m, &b.upper.argument, &expected).unwrap() != Ordering::Less);
        b.upper.argument = integer(0);
        assert!(verify_quantile(&c, law, &p, &w, &result).is_err());
    }
    assert_eq!(
        quantile(&c, Law::Student { df: 1 }, &integer(0), &w).unwrap(),
        Quantile::NegativeInfinity
    );
    assert!(quantile(&c, Law::Student { df: 0 }, &p, &w).is_err());
}
