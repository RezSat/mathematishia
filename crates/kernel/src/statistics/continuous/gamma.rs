//! Positive integer and half-integer gamma laws, with checked rational
//! enclosures and explicit singular endpoint densities. Absolute accuracy.
use super::*;
use crate::certified_constants::{PiEnclosure, pi_with_meter, verify_pi_with_meter};
use crate::certified_interval::{SqrtEnclosure, sqrt_with_meter, verify_sqrt_with_meter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Density {
    Finite(RationalInterval),
    Infinite,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HalfWitness {
    pub last: u32,
    pub sum: Rational,
    pub tail: Rational,
    pub sqrt_x: SqrtEnclosure,
    pub pi: PiEnclosure,
    pub sqrt_pi_lower: SqrtEnclosure,
    pub sqrt_pi_upper: SqrtEnclosure,
    pub decay: Decay,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Witness {
    Integer(Box<Decay>),
    Half(Box<HalfWitness>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gamma {
    pub cdf: RationalInterval,
    pub survival: RationalInterval,
    pub density: Density,
    pub mean: Rational,
    pub variance: Rational,
    pub witness: Option<Box<Witness>>,
}

struct Point {
    cdf: RationalInterval,
    survival: RationalInterval,
    density: RationalInterval,
    witness: Witness,
}

fn ratio(m: &mut Meter, x: &Rational, n: i64) -> Result<Rational, IntervalError> {
    rop(m, x, &integer(n), Divide)
}

fn precision(m: &mut Meter, target: &Rational) -> Result<u32, IntervalError> {
    let mut step = integer(1);
    for p in 1..=256 {
        step = ratio(m, &step, 2)?;
        if compare(m, &step, target)? != Ordering::Greater {
            return Ok(p);
        }
    }
    Err(IntervalError::InvalidPrecision)
}

fn root(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    p: u32,
    supplied: Option<&SqrtEnclosure>,
) -> Result<SqrtEnclosure, IntervalError> {
    if let Some(proof) = supplied {
        verify_sqrt_with_meter(ctx, x, p, proof, m)?;
        Ok(proof.clone())
    } else {
        sqrt_with_meter(ctx, x, p, m)
    }
}

fn pi(
    ctx: &EvaluationContext,
    m: &mut Meter,
    target: &Rational,
    supplied: Option<&PiEnclosure>,
) -> Result<PiEnclosure, IntervalError> {
    if let Some(proof) = supplied {
        admit_interval(ctx, &proof.interval)?;
        for x in [
            &proof.atan_one_fifth.partial_sum,
            &proof.atan_one_fifth.next_term,
            &proof.atan_one_over_239.partial_sum,
            &proof.atan_one_over_239.next_term,
        ] {
            ctx.check_rational(x)?;
        }
        verify_pi_with_meter(m, target, proof)?;
        Ok(proof.clone())
    } else {
        pi_with_meter(ctx, target, m)
    }
}

fn decay_proof(
    ctx: &EvaluationContext,
    m: &mut Meter,
    x: &Rational,
    target: &Rational,
    supplied: Option<&Decay>,
) -> Result<Decay, IntervalError> {
    if let Some(proof) = supplied {
        check_decay(ctx, m, x, target, proof)?;
        Ok(proof.clone())
    } else {
        decay_with_meter(ctx, m, x, target)
    }
}

fn integer_point(
    ctx: &EvaluationContext,
    m: &mut Meter,
    n: u32,
    x: &Rational,
    width: &Rational,
    supplied: Option<&Witness>,
) -> Result<Point, IntervalError> {
    let mut term = integer(1);
    let mut sum = term.clone();
    for k in 1..n {
        let t = rop(m, &term, x, Multiply)?;
        term = ratio(m, &t, i64::from(k))?;
        sum = rop(m, &sum, &term, Add)?;
    }
    let target = rop(m, width, &sum, Divide)?;
    let supplied = match supplied {
        Some(Witness::Integer(p)) => Some(p.as_ref()),
        Some(_) => return Err(IntervalError::InvalidCertificate),
        None => None,
    };
    // Q(n,x) = exp(-x) sum_{k=0}^{n-1} x^k/k!.
    let decay = decay_proof(ctx, m, x, &target, supplied)?;
    let raw = scale_positive(m, &decay.interval, &sum)?;
    let survival = clip_probability(m, &raw)?;
    let cdf = complement(m, &survival)?;
    let density = scale_positive(m, &decay.interval, &term)?;
    Ok(Point {
        cdf,
        survival,
        density,
        witness: Witness::Integer(Box::new(decay)),
    })
}

fn half_series(
    m: &mut Meter,
    a: u32,
    x: &Rational,
    target: &Rational,
    last: Option<u32>,
) -> Result<(u32, Rational, Rational), IntervalError> {
    if last.is_some_and(|n| n > 512) {
        return Err(IntervalError::InvalidCertificate);
    }
    let twice_x = rop(m, x, &integer(2), Multiply)?;
    let mut term = integer(1);
    let mut sum = integer(0);
    for n in 0..=512 {
        sum = rop(m, &sum, &term, Add)?;
        let numerator = rop(m, &term, &twice_x, Multiply)?;
        let denominator = i64::from(a) + 2 * i64::from(n) + 2;
        let next = ratio(m, &numerator, denominator)?;
        let twice_next_ratio = ratio(m, &twice_x, denominator + 2)?;
        let half = ratio(m, &integer(1), 2)?;
        // Ratios after the first omitted term decrease. When <= 1/2,
        // the entire omitted positive series is <= 2 * next.
        if compare(m, &twice_next_ratio, &half)? != Ordering::Greater {
            let tail = rop(m, &next, &integer(2), Multiply)?;
            if compare(m, &tail, target)? != Ordering::Greater && last.is_none_or(|k| k == n) {
                return Ok((n, sum, tail));
            }
        }
        if last == Some(n) {
            return Err(IntervalError::InvalidCertificate);
        }
        term = next;
    }
    Err(IntervalError::TermLimit)
}

fn half_point(
    ctx: &EvaluationContext,
    m: &mut Meter,
    a: u32,
    x: &Rational,
    width: &Rational,
    supplied: Option<&Witness>,
) -> Result<Point, IntervalError> {
    let supplied = match supplied {
        Some(Witness::Half(p)) => Some(p.as_ref()),
        Some(_) => return Err(IntervalError::InvalidCertificate),
        None => None,
    };
    // Gamma(a/2+1) = c sqrt(pi), a odd. P = e^-x x^(a/2)
    // / Gamma(a/2+1) times the positive series 1F1(1;a/2+1;x).
    let mut c = integer(1);
    let mut power = integer(1);
    for j in 0..=a / 2 {
        let t = rop(m, &c, &integer(i64::from(2 * j + 1)), Multiply)?;
        c = ratio(m, &t, 2)?;
        if j < a / 2 {
            power = rop(m, &power, x, Multiply)?;
        }
    }
    let shape = ratio(m, &integer(i64::from(a)), 2)?;
    let density_scale = rop(m, &shape, x, Divide)?;
    let density_adjust = rop(m, &density_scale, &integer(1), Add)?;
    let base_width = rop(m, width, &density_adjust, Divide)?;
    let factor = rop(m, &power, &c, Divide)?;
    let one_plus_x = rop(m, x, &integer(1), Add)?;
    let factor_bound = rop(m, &factor, &one_plus_x, Multiply)?;
    let bound = rop(m, &factor_bound, &integer(1), Add)?;
    let series_width = rop(m, &base_width, &bound, Divide)?;
    let series_target = ratio(m, &series_width, 16)?;
    let (last, sum, tail) = half_series(m, a, x, &series_target, supplied.map(|p| p.last))?;
    if let Some(p) = supplied {
        ctx.check_rational(&p.sum)?;
        ctx.check_rational(&p.tail)?;
        require(p.sum == sum && p.tail == tail)?;
    }
    let sum_upper = rop(m, &sum, &tail, Add)?;
    let sum_bound = rop(m, &sum_upper, &integer(1), Add)?;
    let scale = rop(m, &bound, &sum_bound, Multiply)?;
    let target = rop(m, &base_width, &scale, Divide)?;
    let target = ratio(m, &target, 64)?;
    let precision = precision(m, &target)?;
    let sqrt_x = root(ctx, m, x, precision, supplied.map(|p| &p.sqrt_x))?;
    let pi = pi(ctx, m, &target, supplied.map(|p| &p.pi))?;
    let sqrt_pi_lower = root(
        ctx,
        m,
        pi.interval.lower(),
        precision,
        supplied.map(|p| &p.sqrt_pi_lower),
    )?;
    let sqrt_pi_upper = root(
        ctx,
        m,
        pi.interval.upper(),
        precision,
        supplied.map(|p| &p.sqrt_pi_upper),
    )?;
    let decay = decay_proof(ctx, m, x, &target, supplied.map(|p| &p.decay))?;
    let denominator_lower = sqrt_pi_lower.interval.lower();
    let denominator_upper = sqrt_pi_upper.interval.upper();
    require(denominator_lower.numerator() > &Integer::zero())?;
    let lo = rop(m, &factor, sqrt_x.interval.lower(), Multiply)?;
    let hi = rop(m, &factor, sqrt_x.interval.upper(), Multiply)?;
    let lo = rop(m, &lo, decay.interval.lower(), Multiply)?;
    let hi = rop(m, &hi, decay.interval.upper(), Multiply)?;
    let lo = rop(m, &lo, denominator_upper, Divide)?;
    let hi = rop(m, &hi, denominator_lower, Divide)?;
    let raw_lower = rop(m, &lo, &sum, Multiply)?;
    let raw_upper = rop(m, &hi, &sum_upper, Multiply)?;
    let raw = interval(m, raw_lower, raw_upper)?;
    let cdf = clip_probability(m, &raw)?;
    let survival = complement(m, &cdf)?;
    let prefix = interval(m, lo, hi)?;
    let density = scale_positive(m, &prefix, &density_scale)?;
    Ok(Point {
        cdf,
        survival,
        density,
        witness: Witness::Half(Box::new(HalfWitness {
            last,
            sum,
            tail,
            sqrt_x,
            pi,
            sqrt_pi_lower,
            sqrt_pi_upper,
            decay,
        })),
    })
}

fn calculate(
    ctx: &EvaluationContext,
    m: &mut Meter,
    twice_shape: u32,
    rate: &Rational,
    x: &Rational,
    width: &Rational,
    supplied: Option<&Gamma>,
) -> Result<Gamma, IntervalError> {
    ctx.check_rational(rate)?;
    ctx.check_rational(x)?;
    admit_width(ctx, width)?;
    if twice_shape == 0 || rate.numerator() <= &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    if twice_shape > 32 {
        return Err(IntervalError::UnsupportedDomain);
    }
    let shape = ratio(m, &integer(i64::from(twice_shape)), 2)?;
    let mean = rop(m, &shape, rate, Divide)?;
    let variance = rop(m, &mean, rate, Divide)?;
    let (cdf, survival, density, witness) = if x.numerator() <= &Integer::zero() {
        let density = if x.numerator().is_zero() && twice_shape == 1 {
            Density::Infinite
        } else {
            let value = if x.numerator().is_zero() && twice_shape == 2 {
                rate.clone()
            } else {
                integer(0)
            };
            Density::Finite(point(m, value)?)
        };
        (point(m, integer(0))?, point(m, integer(1))?, density, None)
    } else {
        let arg = rop(m, rate, x, Multiply)?;
        if compare(m, &arg, &integer(128))? == Ordering::Greater {
            return Err(IntervalError::UnsupportedDomain);
        }
        let scale = rop(m, rate, &integer(1), Add)?;
        let target = rop(m, width, &scale, Divide)?;
        let witness = if let Some(p) = supplied {
            Some(
                p.witness
                    .as_deref()
                    .ok_or(IntervalError::InvalidCertificate)?,
            )
        } else {
            None
        };
        let at = if twice_shape.is_multiple_of(2) {
            integer_point(ctx, m, twice_shape / 2, &arg, &target, witness)?
        } else {
            half_point(ctx, m, twice_shape, &arg, &target, witness)?
        };
        let density = scale_positive(m, &at.density, rate)?;
        (
            at.cdf,
            at.survival,
            Density::Finite(density),
            Some(Box::new(at.witness)),
        )
    };
    for value in [&cdf, &survival] {
        admit_interval(ctx, value)?;
        require(width_at_most(m, value, width)?)?;
    }
    if let Density::Finite(value) = &density {
        admit_interval(ctx, value)?;
        require(width_at_most(m, value, width)?)?;
    }
    ctx.check_rational(&mean)?;
    ctx.check_rational(&variance)?;
    let result = Gamma {
        cdf,
        survival,
        density,
        mean,
        variance,
        witness,
    };
    if let Some(p) = supplied {
        admit_interval(ctx, &p.cdf)?;
        admit_interval(ctx, &p.survival)?;
        if let Density::Finite(v) = &p.density {
            admit_interval(ctx, v)?;
        }
        ctx.check_rational(&p.mean)?;
        ctx.check_rational(&p.variance)?;
        require(*p == result)?;
    }
    Ok(result)
}

/// Positive half-integer shape (encoded doubled), positive rate.
/// CDF and survival are regularized incomplete gamma at rate*x.
pub fn gamma(
    ctx: &EvaluationContext,
    twice_shape: u32,
    rate: &Rational,
    x: &Rational,
    width: &Rational,
) -> Result<Gamma, IntervalError> {
    calculate(ctx, &mut Meter::new(ctx), twice_shape, rate, x, width, None)
}

pub fn verify_gamma(
    ctx: &EvaluationContext,
    twice_shape: u32,
    rate: &Rational,
    x: &Rational,
    width: &Rational,
    proof: &Gamma,
) -> Result<(), IntervalError> {
    calculate(
        ctx,
        &mut Meter::new(ctx),
        twice_shape,
        rate,
        x,
        width,
        Some(proof),
    )?;
    Ok(())
}

pub fn regularized_gamma(
    ctx: &EvaluationContext,
    twice_shape: u32,
    x: &Rational,
    width: &Rational,
) -> Result<Gamma, IntervalError> {
    if x.numerator() < &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    gamma(ctx, twice_shape, &integer(1), x, width)
}

/// Central chi-square with positive integer degrees of freedom <= 16.
pub fn chi_square(
    ctx: &EvaluationContext,
    df: u32,
    x: &Rational,
    width: &Rational,
) -> Result<Gamma, IntervalError> {
    if df > 16 {
        return Err(IntervalError::UnsupportedDomain);
    }
    let mut m = Meter::new(ctx);
    let rate = ratio(&mut m, &integer(1), 2)?;
    calculate(ctx, &mut m, df, &rate, x, width, None)
}

pub fn verify_chi_square(
    ctx: &EvaluationContext,
    df: u32,
    x: &Rational,
    width: &Rational,
    proof: &Gamma,
) -> Result<(), IntervalError> {
    if df > 16 {
        return Err(IntervalError::UnsupportedDomain);
    }
    let mut m = Meter::new(ctx);
    let rate = ratio(&mut m, &integer(1), 2)?;
    calculate(ctx, &mut m, df, &rate, x, width, Some(proof))?;
    Ok(())
}

#[test]
fn exact_endpoints_and_integer_tail() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let w = f(1, 1000);
    let singular = gamma(&c, 1, &integer(2), &integer(0), &w).unwrap();
    assert_eq!(singular.density, Density::Infinite);
    assert_eq!(singular.mean, f(1, 4));
    let g = gamma(&c, 4, &integer(1), &integer(1), &w).unwrap();
    let mut m = Meter::new(&c);
    assert_eq!(
        compare(&mut m, g.survival.lower(), &f(735, 1000)).unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        compare(&mut m, g.survival.upper(), &f(737, 1000)).unwrap(),
        Ordering::Less
    );
    verify_gamma(&c, 4, &integer(1), &integer(1), &w, &g).unwrap();
    let chi = chi_square(&c, 2, &integer(2), &w).unwrap();
    assert_eq!(chi.mean, integer(2));
    assert_eq!(chi.variance, integer(4));
    verify_chi_square(&c, 2, &integer(2), &w, &chi).unwrap();
    assert!(chi_square(&c, 0, &integer(1), &w).is_err());
}

#[test]
fn half_integer_positive_series_and_mutation() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let w = f(1, 1000);
    let mut g = regularized_gamma(&c, 1, &integer(1), &w).unwrap();
    let mut m = Meter::new(&c);
    assert_eq!(
        compare(&mut m, g.cdf.lower(), &f(842, 1000)).unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        compare(&mut m, g.cdf.upper(), &f(844, 1000)).unwrap(),
        Ordering::Less
    );
    verify_gamma(&c, 1, &integer(1), &integer(1), &w, &g).unwrap();
    let Witness::Half(p) = g.witness.as_deref_mut().unwrap() else {
        panic!("half-integer witness");
    };
    p.sum = integer(1);
    assert!(verify_gamma(&c, 1, &integer(1), &integer(1), &w, &g).is_err());
    let g = regularized_gamma(&c, 3, &integer(1), &w).unwrap();
    assert_eq!(
        compare(&mut m, g.cdf.lower(), &f(427, 1000)).unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        compare(&mut m, g.cdf.upper(), &f(429, 1000)).unwrap(),
        Ordering::Less
    );
}
