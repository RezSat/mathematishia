//! Poisson probabilities and conservative finite-search quantiles.
use super::*;

fn input(
    ctx: &EvaluationContext,
    m: &mut Meter,
    lambda: &Rational,
    k: usize,
    width: &Rational,
) -> Result<(), IntervalError> {
    ctx.check_rational(lambda)?;
    admit_width(ctx, width)?;
    if lambda.numerator() < &Integer::zero() {
        return Err(IntervalError::Undefined);
    }
    if k > 4096 || compare(m, lambda, &integer(128))? == Ordering::Greater {
        return Err(IntervalError::UnsupportedDomain);
    }
    Ok(())
}

fn advance(
    m: &mut Meter,
    term: &Rational,
    lambda: &Rational,
    k: usize,
) -> Result<Rational, IntervalError> {
    let product = rop(m, term, lambda, Multiply)?;
    rop(m, &product, &integer(k as i64 + 1), Divide)
}

fn factors(
    m: &mut Meter,
    lambda: &Rational,
    k: usize,
) -> Result<(Rational, Rational), IntervalError> {
    let mut term = integer(1);
    let mut sum = term.clone();
    for j in 0..k {
        term = advance(m, &term, lambda, j)?;
        sum = rop(m, &sum, &term, Add)?;
    }
    Ok((term, sum))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poisson {
    pub decay: Decay,
    pub mass: RationalInterval,
    pub cdf: RationalInterval,
    pub survival: RationalInterval,
    /// If present, a direct geometric majorant on the omitted tail.
    pub geometric_tail: Option<Rational>,
}

fn calculate(
    ctx: &EvaluationContext,
    m: &mut Meter,
    lambda: &Rational,
    k: usize,
    width: &Rational,
    witness: Option<&Poisson>,
) -> Result<Poisson, IntervalError> {
    input(ctx, m, lambda, k, width)?;
    let (term, sum) = factors(m, lambda, k)?;
    let target = rop(m, width, &sum, Divide)?;
    let decay = if let Some(w) = witness {
        check_decay(ctx, m, lambda, &target, &w.decay)?;
        w.decay.clone()
    } else {
        decay_with_meter(ctx, m, lambda, &target)?
    };
    let mass_raw = scale_positive(m, &decay.interval, &term)?;
    let mass = clip_probability(m, &mass_raw)?;
    let cdf_raw = scale_positive(m, &decay.interval, &sum)?;
    let cdf = clip_probability(m, &cdf_raw)?;
    let mut survival = complement(m, &cdf)?;
    let k2 = integer(k as i64 + 2);
    let geometric_tail = if compare(m, lambda, &k2)? == Ordering::Less {
        let next = advance(m, &term, lambda, k)?;
        let ratio = rop(m, lambda, &k2, Divide)?;
        let gap = rop(m, &integer(1), &ratio, Subtract)?;
        let next_upper = rop(m, decay.interval.upper(), &next, Multiply)?;
        let bound = rop(m, &next_upper, &gap, Divide)?;
        if compare(m, &bound, survival.upper())? == Ordering::Less {
            survival = interval(m, survival.lower().clone(), bound.clone())?;
        }
        Some(bound)
    } else {
        None
    };
    for value in [&mass, &cdf, &survival] {
        admit_interval(ctx, value)?;
        require(width_at_most(m, value, width)?)?;
    }
    Ok(Poisson {
        decay,
        mass,
        cdf,
        survival,
        geometric_tail,
    })
}

/// Mean and variance are both lambda. At lambda=0 the law is a point
/// mass at zero. The direct tail bound is independent of CDF cancellation.
pub fn probabilities(
    ctx: &EvaluationContext,
    lambda: &Rational,
    k: usize,
    width: &Rational,
) -> Result<Poisson, IntervalError> {
    calculate(ctx, &mut Meter::new(ctx), lambda, k, width, None)
}

pub fn verify_probabilities(
    ctx: &EvaluationContext,
    lambda: &Rational,
    k: usize,
    width: &Rational,
    proof: &Poisson,
) -> Result<(), IntervalError> {
    require(calculate(ctx, &mut Meter::new(ctx), lambda, k, width, Some(proof))? == *proof)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuantileStatus {
    Finite(usize),
    /// First k whose enclosure overlaps the target; no guessed rounding.
    UnresolvedAt(usize),
    BeyondCap,
    Infinite,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantile {
    pub status: QuantileStatus,
    pub decay: Option<Decay>,
}

fn inverse(
    ctx: &EvaluationContext,
    m: &mut Meter,
    lambda: &Rational,
    p: &Rational,
    cap: usize,
    decay_width: &Rational,
    witness: Option<&Quantile>,
) -> Result<Quantile, IntervalError> {
    input(ctx, m, lambda, cap, decay_width)?;
    probability(ctx, p)?;
    if *p == integer(0) {
        return Err(IntervalError::Undefined);
    }
    if *lambda == integer(0) {
        return Ok(Quantile {
            status: QuantileStatus::Finite(0),
            decay: None,
        });
    }
    if *p == integer(1) {
        return Ok(Quantile {
            status: QuantileStatus::Infinite,
            decay: None,
        });
    }
    let decay = if let Some(w) = witness {
        let proof = w.decay.as_ref().ok_or(IntervalError::InvalidCertificate)?;
        check_decay(ctx, m, lambda, decay_width, proof)?;
        proof.clone()
    } else {
        decay_with_meter(ctx, m, lambda, decay_width)?
    };
    let mut term = integer(1);
    let mut sum = term.clone();
    let mut status = QuantileStatus::BeyondCap;
    for k in 0..=cap {
        let raw = scale_positive(m, &decay.interval, &sum)?;
        let cdf = clip_probability(m, &raw)?;
        if compare(m, cdf.upper(), p)? != Ordering::Less {
            status = if compare(m, cdf.lower(), p)? != Ordering::Less {
                QuantileStatus::Finite(k)
            } else {
                QuantileStatus::UnresolvedAt(k)
            };
            break;
        }
        if k < cap {
            term = advance(m, &term, lambda, k)?;
            sum = rop(m, &sum, &term, Add)?;
        }
    }
    Ok(Quantile {
        status,
        decay: Some(decay),
    })
}

/// decay_width controls the enclosure of exp(-lambda), not the quantile.
/// The caller can refine an unresolved overlap using a smaller width.
pub fn quantile(
    ctx: &EvaluationContext,
    lambda: &Rational,
    p: &Rational,
    cap: usize,
    decay_width: &Rational,
) -> Result<Quantile, IntervalError> {
    inverse(ctx, &mut Meter::new(ctx), lambda, p, cap, decay_width, None)
}

pub fn verify_quantile(
    ctx: &EvaluationContext,
    lambda: &Rational,
    p: &Rational,
    cap: usize,
    decay_width: &Rational,
    proof: &Quantile,
) -> Result<(), IntervalError> {
    require(
        inverse(
            ctx,
            &mut Meter::new(ctx),
            lambda,
            p,
            cap,
            decay_width,
            Some(proof),
        )? == *proof,
    )
}

#[test]
fn exact_degenerate_and_quantile() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let width = f(1, 1000);
    let zero = probabilities(&c, &integer(0), 2, &width).unwrap();
    assert_eq!(zero.mass.upper(), &integer(0));
    assert_eq!(zero.cdf.lower(), &integer(1));
    let a = probabilities(&c, &integer(1), 0, &width).unwrap();
    assert!(
        compare(&mut Meter::new(&c), a.mass.lower(), &f(36, 100)).unwrap() == Ordering::Greater
    );
    let mut b = probabilities(&c, &integer(1), 1, &width).unwrap();
    verify_probabilities(&c, &integer(1), 1, &width, &b).unwrap();
    b.geometric_tail = Some(integer(0));
    assert!(verify_probabilities(&c, &integer(1), 1, &width, &b).is_err());
    let p = f(1, 2);
    let q = quantile(&c, &integer(1), &p, 10, &width).unwrap();
    assert_eq!(q.status, QuantileStatus::Finite(1));
    verify_quantile(&c, &integer(1), &p, 10, &width, &q).unwrap();
    assert_eq!(
        quantile(&c, &integer(1), &integer(1), 0, &width)
            .unwrap()
            .status,
        QuantileStatus::Infinite
    );
    assert_eq!(
        quantile(&c, &integer(1), &p, 0, &width).unwrap().status,
        QuantileStatus::BeyondCap
    );
}
