//! Quantile conventions and exact weighted statistics for complete samples.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weights {
    Population,
    /// Counts of independent replicated observations.
    Frequency,
    /// Fixed relative weights on independent, equal-variance observations.
    Reliability,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weighted {
    pub total: Rational,
    pub mean: Rational,
    pub population_variance: Rational,
    pub adjusted_variance: Option<Rational>,
    pub convention: Weights,
    pub quantile: Rational,
}

fn prepare(
    ctx: &EvaluationContext,
    values: &[Rational],
    level: &Rational,
) -> Result<WorkBudget, Error> {
    if values.is_empty() {
        return Err(Error::InvalidInput);
    }
    if values.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    probability(ctx, &mut b, level)?;
    for x in values {
        admit(ctx, &mut b, x)?;
    }
    Ok(b)
}

pub fn type_seven(
    ctx: &EvaluationContext,
    values: &[Rational],
    level: &Rational,
) -> Result<Rational, Error> {
    let mut b = prepare(ctx, values, level)?;
    let order = sorted(&mut b, values)?;
    let h = b.multiply_scalar(&q(values.len() - 1), level)?;
    let (floor, _) = h
        .numerator()
        .div_rem_euclidean(h.denominator())
        .ok_or(Error::InvalidCertificate)?;
    let i = floor.try_i64().ok_or(Error::InvalidCertificate)? as usize;
    require(i < order.len())?;
    let x = &values[order[i]];
    let y = &values[order[(i + 1).min(order.len() - 1)]];
    let delta = b.subtract_scalar(y, x)?;
    let part = b.subtract_scalar(&h, &q(i))?;
    let step = b.multiply_scalar(&part, &delta)?;
    let answer = b.add_scalar(x, &step)?;
    require(le(&mut b, x, &answer)? && le(&mut b, &answer, y)?)?;
    Ok(answer)
}

/// Inverse empirical CDF. Zero weights do not enter the support.
/// The adjusted variance is absent for population weights or zero
/// effective degrees of freedom.
pub fn summarize(
    ctx: &EvaluationContext,
    values: &[Rational],
    weights: &[Rational],
    convention: Weights,
    level: &Rational,
) -> Result<Weighted, Error> {
    if values.len() != weights.len() {
        return Err(Error::InvalidInput);
    }
    let mut b = prepare(ctx, values, level)?;
    let (mut total, mut squares, mut sum, mut raw) = (q(0), q(0), q(0), q(0));
    for (x, w) in values.iter().zip(weights) {
        admit(ctx, &mut b, w)?;
        if w.numerator() < &Integer::zero()
            || (convention == Weights::Frequency && !w.denominator().is_one())
        {
            return Err(Error::InvalidInput);
        }
        if w.numerator().is_zero() {
            continue;
        }
        total = b.add_scalar(&total, w)?;
        let ww = square(&mut b, w)?;
        squares = b.add_scalar(&squares, &ww)?;
        let wx = b.multiply_scalar(w, x)?;
        sum = b.add_scalar(&sum, &wx)?;
        let wxx = b.multiply_scalar(&wx, x)?;
        raw = b.add_scalar(&raw, &wxx)?;
    }
    if total.numerator().is_zero() {
        return Err(Error::InvalidInput);
    }
    let mean = b.quotient(&sum, &total)?;
    let target = b.multiply_scalar(&total, level)?;
    let mut cumulative = q(0);
    let mut quantile = None;
    let mut central = q(0);
    for i in sorted(&mut b, values)? {
        let w = &weights[i];
        if !w.numerator().is_zero() {
            let diff = b.subtract_scalar(&values[i], &mean)?;
            let sq = square(&mut b, &diff)?;
            let term = b.multiply_scalar(w, &sq)?;
            central = b.add_scalar(&central, &term)?;
            cumulative = b.add_scalar(&cumulative, w)?;
            if quantile.is_none() && le(&mut b, &target, &cumulative)? {
                quantile = Some(values[i].clone());
            }
        }
    }
    let shift = b.multiply_scalar(&sum, &mean)?;
    require(b.subtract_scalar(&raw, &shift)? == central && cumulative == total)?;
    let population_variance = b.quotient(&central, &total)?;
    let correction = match convention {
        Weights::Population => total.clone(),
        Weights::Frequency => q(1),
        Weights::Reliability => b.quotient(&squares, &total)?,
    };
    let divisor = b.subtract_scalar(&total, &correction)?;
    let adjusted_variance = if divisor.numerator().is_zero() {
        None
    } else {
        Some(b.quotient(&central, &divisor)?)
    };
    Ok(Weighted {
        total,
        mean,
        population_variance,
        adjusted_variance,
        convention,
        quantile: quantile.ok_or(Error::InvalidCertificate)?,
    })
}

#[test]
fn conventions() {
    let c = EvaluationContext::default();
    let x = [q(3), q(1), q(0)];
    let w = [q(3), q(1), q(0)];
    let s = summarize(&c, &x, &w, Weights::Frequency, &frac(1, 2)).unwrap();
    assert_eq!(s.mean, frac(5, 2));
    assert_eq!(s.population_variance, frac(3, 4));
    assert_eq!(s.adjusted_variance, Some(q(1)));
    assert_eq!(s.quantile, q(3));
    let t = summarize(&c, &x, &w, Weights::Reliability, &q(0)).unwrap();
    assert_eq!(t.adjusted_variance, Some(q(2)));
    assert_eq!(t.quantile, q(1));
    let data = [q(3), q(2), q(4), q(1)];
    assert_eq!(type_seven(&c, &data, &frac(1, 4)), Ok(frac(7, 4)));
    assert_eq!(type_seven(&c, &data, &q(1)), Ok(q(4)));
}
