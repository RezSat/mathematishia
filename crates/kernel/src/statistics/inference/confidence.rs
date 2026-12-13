//! Exact equal-tailed Clopper–Pearson inversion for iid Bernoulli trials.
//! Endpoint enclosures are not posterior probabilities.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bracket {
    pub lower: Rational,
    pub upper: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfidenceInterval {
    pub lower_endpoint: Bracket,
    pub upper_endpoint: Bracket,
}

impl ConfidenceInterval {
    /// Outward enclosure of the exact equal-tailed confidence interval.
    pub fn conservative(&self) -> (&Rational, &Rational) {
        (&self.lower_endpoint.lower, &self.upper_endpoint.upper)
    }
}

fn admit_input(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    k: usize,
    alpha: &Rational,
    width: &Rational,
) -> Result<Rational, Error> {
    if n == 0 || k > n {
        return Err(Error::InvalidInput);
    }
    if n > 512 {
        return Err(Error::UnsupportedSize);
    }
    probability(ctx, b, alpha)?;
    probability(ctx, b, width)?;
    if *alpha == q(0) || *alpha == q(1) || *width == q(0) {
        return Err(Error::InvalidInput);
    }
    Ok(b.quotient(alpha, &q(2))?)
}

// The inclusive upper tail is strictly increasing in p for 1<=k<=n,
// since its derivative is n*C(n-1,k-1)*p^(k-1)*(1-p)^(n-k).
fn tail(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    k: usize,
    p: &Rational,
) -> Result<Rational, Error> {
    let masses = binomial_masses(ctx, b, n, p)?;
    let mut upper = q(0);
    let mut lower = q(0);
    for (i, x) in masses.iter().enumerate() {
        if i >= k {
            upper = b.add_scalar(&upper, x)?;
        } else {
            lower = b.add_scalar(&lower, x)?;
        }
    }
    require(b.add_scalar(&upper, &lower)? == q(1))?;
    Ok(upper)
}

fn point(value: Rational) -> Bracket {
    Bracket {
        lower: value.clone(),
        upper: value,
    }
}

fn small_enough(b: &mut WorkBudget, bracket: &Bracket, width: &Rational) -> Result<bool, Error> {
    let difference = b.subtract_scalar(&bracket.upper, &bracket.lower)?;
    le(b, &difference, width)
}

fn invert(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    k: usize,
    level: &Rational,
    width: &Rational,
) -> Result<Bracket, Error> {
    if k == 0 {
        return Ok(point(q(0)));
    }
    if n == 1 {
        return Ok(point(level.clone()));
    }
    let mut bracket = Bracket {
        lower: q(0),
        upper: q(1),
    };
    for _ in 0..256 {
        if small_enough(b, &bracket, width)? {
            return Ok(bracket);
        }
        let sum = b.add_scalar(&bracket.lower, &bracket.upper)?;
        let mid = b.quotient(&sum, &q(2))?;
        let value = tail(ctx, b, n, k, &mid)?;
        if value == *level {
            return Ok(point(mid));
        }
        if le(b, &value, level)? {
            bracket.lower = mid;
        } else {
            bracket.upper = mid;
        }
    }
    if small_enough(b, &bracket, width)? {
        Ok(bracket)
    } else {
        Err(Error::UnsupportedSize)
    }
}

// Reflect failures into successes, exchanging the two endpoints.
fn reflect(b: &mut WorkBudget, bracket: &Bracket) -> Result<Bracket, Error> {
    Ok(Bracket {
        lower: b.subtract_scalar(&q(1), &bracket.upper)?,
        upper: b.subtract_scalar(&q(1), &bracket.lower)?,
    })
}

fn check_root(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    k: usize,
    level: &Rational,
    width: &Rational,
    bracket: &Bracket,
) -> Result<(), Error> {
    probability(ctx, b, &bracket.lower)?;
    probability(ctx, b, &bracket.upper)?;
    require(le(b, &bracket.lower, &bracket.upper)?)?;
    require(small_enough(b, bracket, width)?)?;
    if k == 0 {
        return require(*bracket == point(q(0)));
    }
    let at_lower = tail(ctx, b, n, k, &bracket.lower)?;
    let at_upper = tail(ctx, b, n, k, &bracket.upper)?;
    require(le(b, &at_lower, level)? && le(b, level, &at_upper)?)
}

fn check(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    k: usize,
    level: &Rational,
    width: &Rational,
    answer: &ConfidenceInterval,
) -> Result<(), Error> {
    check_root(ctx, b, n, k, level, width, &answer.lower_endpoint)?;
    probability(ctx, b, &answer.upper_endpoint.lower)?;
    probability(ctx, b, &answer.upper_endpoint.upper)?;
    let reflected = reflect(b, &answer.upper_endpoint)?;
    check_root(ctx, b, n, n - k, level, width, &reflected)?;
    require(le(
        b,
        &answer.lower_endpoint.lower,
        &answer.upper_endpoint.upper,
    )?)
}

/// The confidence procedure has coverage at least 1-alpha under the iid
/// Bernoulli model, by inversion of two one-sided exact tests and the union
/// bound. Bisection returns outward rational endpoint enclosures only.
pub fn clopper_pearson(
    ctx: &EvaluationContext,
    n: usize,
    k: usize,
    alpha: &Rational,
    width: &Rational,
) -> Result<ConfidenceInterval, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let level = admit_input(ctx, &mut b, n, k, alpha, width)?;
    let lower_endpoint = invert(ctx, &mut b, n, k, &level, width)?;
    let failure_endpoint = invert(ctx, &mut b, n, n - k, &level, width)?;
    let answer = ConfidenceInterval {
        lower_endpoint,
        upper_endpoint: reflect(&mut b, &failure_endpoint)?,
    };
    check(ctx, &mut b, n, k, &level, width, &answer)?;
    Ok(answer)
}

/// Check endpoint tail inequalities rather than repeat the bisection path.
pub fn verify(
    ctx: &EvaluationContext,
    n: usize,
    k: usize,
    alpha: &Rational,
    width: &Rational,
    answer: &ConfidenceInterval,
) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let level = admit_input(ctx, &mut b, n, k, alpha, width)?;
    check(ctx, &mut b, n, k, &level, width, answer)
}

#[test]
fn exact_boundaries_and_certified_roots() {
    let c = EvaluationContext::default();
    let alpha = frac(1, 20);
    let width = frac(1, 10000);
    let empty = clopper_pearson(&c, 1, 0, &alpha, &width).unwrap();
    assert_eq!(empty.conservative(), (&q(0), &frac(39, 40)));
    let full = clopper_pearson(&c, 1, 1, &alpha, &width).unwrap();
    assert_eq!(full.conservative(), (&frac(1, 40), &q(1)));
    let mut answer = clopper_pearson(&c, 2, 1, &alpha, &width).unwrap();
    verify(&c, 2, 1, &alpha, &width, &answer).unwrap();
    let (lo, hi) = answer.conservative();
    let mut b = WorkBudget::new(c.limits());
    assert!(le(&mut b, lo, &frac(13, 1000)).unwrap());
    assert!(le(&mut b, &frac(987, 1000), hi).unwrap());
    assert!(le(&mut b, &frac(12, 1000), lo).unwrap());
    assert!(le(&mut b, hi, &frac(988, 1000)).unwrap());
    answer.lower_endpoint = point(frac(1, 2));
    assert!(verify(&c, 2, 1, &alpha, &width, &answer).is_err());
    assert!(clopper_pearson(&c, 1, 2, &alpha, &width).is_err());
    assert!(clopper_pearson(&c, 0, 0, &alpha, &width).is_err());
}
