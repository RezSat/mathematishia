//! Quantile inversion with a strict monotonicity theorem for the standard
//! normal CDF. No arbitrary caller-provided monotonicity claim is trusted.
use super::*;
use mathema::Integer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub argument: Rational,
    pub evaluation_width: Rational,
    pub enclosure: NormalEnclosure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bracket {
    pub lower: Endpoint,
    pub upper: Endpoint,
    /// True exactly when the requested argument width has been attained.
    pub resolved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quantile {
    NegativeInfinity,
    PositiveInfinity,
    Finite(Box<Bracket>),
}

fn admit(ctx: &EvaluationContext, p: &Rational, width: &Rational) -> Result<(), IntervalError> {
    ctx.check_rational(p)?;
    admit_width(ctx, width)?;
    if p.numerator() < &Integer::zero() || p.numerator() > p.denominator() {
        return Err(IntervalError::Undefined);
    }
    Ok(())
}

fn evaluate(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: Rational,
    w: Rational,
) -> Result<Endpoint, IntervalError> {
    let enclosure = normal_with_meter(ctx, &x, &w, m)?;
    Ok(Endpoint {
        argument: x,
        evaluation_width: w,
        enclosure,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Below,
    Above,
    Equal,
    Overlap,
}

fn side(m: &mut Meter, p: &Rational, e: &Endpoint) -> Result<Side, IntervalError> {
    let lo = compare(m, e.enclosure.cdf.lower(), p)?;
    let hi = compare(m, e.enclosure.cdf.upper(), p)?;
    if lo == Ordering::Equal && hi == Ordering::Equal {
        Ok(Side::Equal)
    } else if hi != Ordering::Greater {
        Ok(Side::Below)
    } else if lo != Ordering::Less {
        Ok(Side::Above)
    } else {
        Ok(Side::Overlap)
    }
}

fn refined(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    p: &Rational,
    start: &Rational,
) -> Result<(Endpoint, Side), IntervalError> {
    let mut width = start.clone();
    for i in 0..=16 {
        let e = evaluate(ctx, m, x.clone(), width.clone())?;
        let s = side(m, p, &e)?;
        if s != Side::Overlap || i == 16 {
            return Ok((e, s));
        }
        width = rop(m, &width, &integer(2), Divide)?;
    }
    Err(IntervalError::TermLimit)
}

fn width_met(
    m: &mut Meter,
    lo: &Endpoint,
    hi: &Endpoint,
    width: &Rational,
) -> Result<bool, IntervalError> {
    let difference = rop(m, &hi.argument, &lo.argument, Subtract)?;
    require(difference.numerator() >= &Integer::zero())?;
    Ok(compare(m, &difference, width)? != Ordering::Greater)
}

fn finite(lower: Endpoint, upper: Endpoint, resolved: bool) -> Quantile {
    Quantile::Finite(Box::new(Bracket {
        lower,
        upper,
        resolved,
    }))
}

/// The normal CDF is continuous and strictly increasing since its density
/// is everywhere positive. Thus certified endpoint inequalities suffice
/// for existence and uniqueness in a bracket. The admitted domain is
/// [-4,4]; outside this range we refuse rather than guess a tail quantile.
pub fn normal_quantile(
    ctx: &EvaluationContext,
    p: &Rational,
    width: &Rational,
) -> Result<Quantile, IntervalError> {
    admit(ctx, p, width)?;
    if *p == integer(0) {
        return Ok(Quantile::NegativeInfinity);
    }
    if *p == integer(1) {
        return Ok(Quantile::PositiveInfinity);
    }
    let mut m = Meter::new(ctx);
    let half = rop(&mut m, &integer(1), &integer(2), Divide)?;
    let start = rop(&mut m, &integer(1), &integer(1024), Divide)?;
    if *p == half {
        let zero = evaluate(ctx, &mut m, integer(0), start)?;
        return Ok(finite(zero.clone(), zero, true));
    }
    // Use a half-bracket; the zero endpoint is exact.
    let negative = compare(&mut m, p, &half)? == Ordering::Less;
    let zero = evaluate(ctx, &mut m, integer(0), start.clone())?;
    let extreme = integer(if negative { -4 } else { 4 });
    let (outer, outer_side) = refined(ctx, &mut m, &extreme, p, &start)?;
    if outer_side == Side::Equal {
        return Ok(finite(outer.clone(), outer, true));
    }
    let (mut lo, mut hi) = match (negative, outer_side) {
        (true, Side::Below) => (outer, zero),
        (false, Side::Above) => (zero, outer),
        (_, Side::Overlap) => return Err(IntervalError::InvalidPrecision),
        _ => return Err(IntervalError::UnsupportedDomain),
    };
    for _ in 0..128 {
        if width_met(&mut m, &lo, &hi, width)? {
            return Ok(finite(lo, hi, true));
        }
        let sum = rop(&mut m, &lo.argument, &hi.argument, Add)?;
        let mid = rop(&mut m, &sum, &integer(2), Divide)?;
        let (e, s) = match refined(ctx, &mut m, &mid, p, &start) {
            Ok(v) => v,
            Err(IntervalError::InvalidPrecision | IntervalError::TermLimit) => {
                return Ok(finite(lo, hi, false));
            }
            Err(e) => return Err(e),
        };
        match s {
            Side::Below => lo = e,
            Side::Above => hi = e,
            Side::Equal => return Ok(finite(e.clone(), e, true)),
            Side::Overlap => return Ok(finite(lo, hi, false)),
        }
    }
    let resolved = width_met(&mut m, &lo, &hi, width)?;
    Ok(finite(lo, hi, resolved))
}

/// Check only the final mathematical bracket, not the search history.
/// An unresolved bracket is valid but makes no optimality claim.
pub fn verify_quantile(
    ctx: &EvaluationContext,
    p: &Rational,
    width: &Rational,
    proof: &Quantile,
) -> Result<(), IntervalError> {
    admit(ctx, p, width)?;
    match proof {
        Quantile::NegativeInfinity => require(*p == integer(0)),
        Quantile::PositiveInfinity => require(*p == integer(1)),
        Quantile::Finite(b) => {
            require(*p != integer(0) && *p != integer(1))?;
            let mut m = Meter::new(ctx);
            for e in [&b.lower, &b.upper] {
                let x = setup(ctx, &mut m, &e.argument, &e.evaluation_width)?;
                check(
                    ctx,
                    &mut m,
                    &e.argument,
                    &x,
                    &e.evaluation_width,
                    &e.enclosure,
                )?;
            }
            require(matches!(
                side(&mut m, p, &b.lower)?,
                Side::Below | Side::Equal
            ))?;
            require(matches!(
                side(&mut m, p, &b.upper)?,
                Side::Above | Side::Equal
            ))?;
            require(width_met(&mut m, &b.lower, &b.upper, width)? == b.resolved)
        }
    }
}

#[test]
fn median_and_checked_nontrivial_bracket() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let width = f(1, 8);
    let median = normal_quantile(&c, &f(1, 2), &width).unwrap();
    let Quantile::Finite(b) = &median else {
        panic!("finite median");
    };
    assert_eq!(b.lower.argument, integer(0));
    assert_eq!(b.upper.argument, integer(0));
    verify_quantile(&c, &f(1, 2), &width, &median).unwrap();
    let p = f(3, 4);
    let mut result = normal_quantile(&c, &p, &width).unwrap();
    verify_quantile(&c, &p, &width, &result).unwrap();
    let Quantile::Finite(b) = &mut result else {
        panic!("finite quartile");
    };
    assert!(b.resolved);
    let mut m = Meter::new(&c);
    assert!(compare(&mut m, &b.lower.argument, &f(7, 10)).unwrap() == Ordering::Less);
    assert!(compare(&mut m, &b.upper.argument, &f(6, 10)).unwrap() == Ordering::Greater);
    b.upper.argument = integer(0);
    assert!(verify_quantile(&c, &p, &width, &result).is_err());
    assert_eq!(
        normal_quantile(&c, &integer(1), &width).unwrap(),
        Quantile::PositiveInfinity
    );
    assert!(normal_quantile(&c, &integer(2), &width).is_err());
}
