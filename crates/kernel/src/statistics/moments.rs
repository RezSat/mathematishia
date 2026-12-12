//! Exact unweighted moments, ordinary least squares and one-way ANOVA.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub n: usize,
    pub sum: Rational,
    pub mean: Rational,
    pub population_variance: Rational,
    pub sample_variance: Option<Rational>,
}

fn summarize(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    values: &[Rational],
) -> Result<Summary, Error> {
    let n = values.len();
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    let mut sum = q(0);
    let mut squares = q(0);
    for x in values {
        admit(ctx, b, x)?;
        sum = b.add_scalar(&sum, x)?;
        let xx = square(b, x)?;
        squares = b.add_scalar(&squares, &xx)?;
    }
    let mean = b.quotient(&sum, &q(n))?;
    let shift = b.multiply_scalar(&sum, &mean)?;
    let central = b.subtract_scalar(&squares, &shift)?;
    let mut check = q(0);
    for x in values {
        let delta = b.subtract_scalar(x, &mean)?;
        let term = square(b, &delta)?;
        check = b.add_scalar(&check, &term)?;
    }
    require(check == central && central.numerator() >= &Integer::zero())?;
    let population_variance = b.quotient(&central, &q(n))?;
    let sample_variance = if n == 1 {
        None
    } else {
        Some(b.quotient(&central, &q(n - 1))?)
    };
    Ok(Summary {
        n,
        sum,
        mean,
        population_variance,
        sample_variance,
    })
}

pub fn describe(ctx: &EvaluationContext, values: &[Rational]) -> Result<Summary, Error> {
    if values.len() > 256 {
        return Err(Error::UnsupportedSize);
    }
    summarize(ctx, &mut WorkBudget::new(ctx.limits()), values)
}

/// Exact Pearson coefficient represented as numerator / sqrt(radicand).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Correlation {
    pub numerator: Rational,
    pub radicand: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paired {
    pub x_mean: Rational,
    pub y_mean: Rational,
    pub xx: Rational,
    pub xy: Rational,
    pub yy: Rational,
    pub covariance: Rational,
    pub correlation: Option<Correlation>,
}

fn paired(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    x: &[Rational],
    y: &[Rational],
) -> Result<Paired, Error> {
    let n = x.len();
    if n != y.len() || n < 2 {
        return Err(Error::InvalidInput);
    }
    if n > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let a = summarize(ctx, b, x)?;
    let d = summarize(ctx, b, y)?;
    let xx = b.multiply_scalar(&a.population_variance, &q(n))?;
    let yy = b.multiply_scalar(&d.population_variance, &q(n))?;
    let mut xy = q(0);
    let mut raw = q(0);
    for (u, v) in x.iter().zip(y) {
        let dx = b.subtract_scalar(u, &a.mean)?;
        let dy = b.subtract_scalar(v, &d.mean)?;
        let term = b.multiply_scalar(&dx, &dy)?;
        xy = b.add_scalar(&xy, &term)?;
        let uv = b.multiply_scalar(u, v)?;
        raw = b.add_scalar(&raw, &uv)?;
    }
    let shift = b.multiply_scalar(&a.sum, &d.mean)?;
    require(b.subtract_scalar(&raw, &shift)? == xy)?;
    let covariance = b.quotient(&xy, &q(n - 1))?;
    let radicand = b.multiply_scalar(&xx, &yy)?;
    let sq = square(b, &xy)?;
    require(le(b, &sq, &radicand)?)?;
    let correlation = (!radicand.numerator().is_zero()).then(|| Correlation {
        numerator: xy.clone(),
        radicand,
    });
    Ok(Paired {
        x_mean: a.mean,
        y_mean: d.mean,
        xx,
        xy,
        yy,
        covariance,
        correlation,
    })
}

pub fn covariance(
    ctx: &EvaluationContext,
    x: &[Rational],
    y: &[Rational],
) -> Result<Paired, Error> {
    paired(ctx, &mut WorkBudget::new(ctx.limits()), x, y)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub intercept: Rational,
    pub slope: Rational,
    pub sse: Rational,
}

pub fn regression(ctx: &EvaluationContext, x: &[Rational], y: &[Rational]) -> Result<Line, Error> {
    if x.len() > 256 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let s = paired(ctx, &mut b, x, y)?;
    if s.xx.numerator().is_zero() {
        return Err(Error::RankDeficient);
    }
    let slope = b.quotient(&s.xy, &s.xx)?;
    let offset = b.multiply_scalar(&slope, &s.x_mean)?;
    let intercept = b.subtract_scalar(&s.y_mean, &offset)?;
    let explained = b.multiply_scalar(&slope, &s.xy)?;
    let sse = b.subtract_scalar(&s.yy, &explained)?;
    let line = Line {
        intercept,
        slope,
        sse,
    };
    residuals(&mut b, x, y, &line)?;
    Ok(line)
}

pub fn verify_regression(
    ctx: &EvaluationContext,
    x: &[Rational],
    y: &[Rational],
    line: &Line,
) -> Result<(), Error> {
    if x.len() > 256 {
        return Err(Error::UnsupportedSize);
    }
    if x.len() != y.len() || x.len() < 2 {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for v in x.iter().chain(y) {
        admit(ctx, &mut b, v)?;
    }
    if x.iter().all(|v| *v == x[0]) {
        return Err(Error::RankDeficient);
    }
    residuals(&mut b, x, y, line)
}

fn residuals(b: &mut WorkBudget, x: &[Rational], y: &[Rational], line: &Line) -> Result<(), Error> {
    for v in [&line.intercept, &line.slope, &line.sse] {
        b.add_scalar(&q(0), v)?;
    }
    let (mut sum, mut cross, mut squares) = (q(0), q(0), q(0));
    for (u, v) in x.iter().zip(y) {
        let scaled = b.multiply_scalar(u, &line.slope)?;
        let fitted = b.add_scalar(&scaled, &line.intercept)?;
        let r = b.subtract_scalar(v, &fitted)?;
        sum = b.add_scalar(&sum, &r)?;
        let ur = b.multiply_scalar(u, &r)?;
        cross = b.add_scalar(&cross, &ur)?;
        let rr = square(b, &r)?;
        squares = b.add_scalar(&squares, &rr)?;
    }
    require(sum == q(0) && cross == q(0) && squares == line.sse)
}

/// F is absent when the within-group mean square vanishes. No tail
/// probability or distributional assumption is inferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anova {
    pub grand_mean: Rational,
    pub between: Rational,
    pub within: Rational,
    pub total: Rational,
    pub degrees: (usize, usize),
    pub f: Option<Rational>,
}

pub fn anova(ctx: &EvaluationContext, groups: &[&[Rational]]) -> Result<Anova, Error> {
    let k = groups.len();
    if k > 64 {
        return Err(Error::UnsupportedSize);
    }
    let mut n = 0;
    for g in groups {
        if g.len() > 4096 - n {
            return Err(Error::UnsupportedSize);
        }
        n += g.len();
    }
    if k < 2 || n <= k {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut summaries = Vec::new();
    let mut sum = q(0);
    for g in groups {
        let s = summarize(ctx, &mut b, g)?;
        sum = b.add_scalar(&sum, &s.sum)?;
        summaries.push(s);
    }
    let grand_mean = b.quotient(&sum, &q(n))?;
    let (mut between, mut within, mut total) = (q(0), q(0), q(0));
    for (g, s) in groups.iter().zip(summaries) {
        let diff = b.subtract_scalar(&s.mean, &grand_mean)?;
        let sq = square(&mut b, &diff)?;
        let ss = b.multiply_scalar(&sq, &q(s.n))?;
        between = b.add_scalar(&between, &ss)?;
        let sw = b.multiply_scalar(&s.population_variance, &q(s.n))?;
        within = b.add_scalar(&within, &sw)?;
        for x in *g {
            let delta = b.subtract_scalar(x, &grand_mean)?;
            let term = square(&mut b, &delta)?;
            total = b.add_scalar(&total, &term)?;
        }
    }
    require(b.add_scalar(&between, &within)? == total)?;
    let degrees = (k - 1, n - k);
    let f = if within.numerator().is_zero() {
        None
    } else {
        let msb = b.quotient(&between, &q(degrees.0))?;
        let msw = b.quotient(&within, &q(degrees.1))?;
        Some(b.quotient(&msb, &msw)?)
    };
    Ok(Anova {
        grand_mean,
        between,
        within,
        total,
        degrees,
        f,
    })
}

#[test]
fn variance_and_fit() {
    let ctx = EvaluationContext::default();
    let x = [q(0), q(1), q(2)];
    let y = [q(1), q(2), q(1)];
    let s = describe(&ctx, &x).unwrap();
    assert_eq!(s.population_variance, frac(2, 3));
    assert_eq!(s.sample_variance, Some(q(1)));
    assert_eq!(describe(&ctx, &x[..1]).unwrap().sample_variance, None);
    let mut fit = regression(&ctx, &x, &y).unwrap();
    assert_eq!(fit.slope, q(0));
    assert_eq!(fit.intercept, frac(4, 3));
    assert_eq!(fit.sse, frac(2, 3));
    fit.sse = q(0);
    assert!(verify_regression(&ctx, &x, &y, &fit).is_err());
    let constant = vec![q(2); 3];
    assert_eq!(regression(&ctx, &constant, &y), Err(Error::RankDeficient));
    assert_eq!(covariance(&ctx, &x, &constant).unwrap().correlation, None);
    let groups: &[&[_]] = &[&[q(1), q(2)], &[q(3), q(4)]];
    let a = anova(&ctx, groups).unwrap();
    assert_eq!((a.between, a.within, a.total), (q(4), q(1), q(5)));
    assert_eq!(a.f, Some(q(8)));
}
