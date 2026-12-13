//! Exact categorical sampling with fixed probabilities or a Dirichlet prior.
//! A beta prior uses category zero for success. No quantile approximation.
use super::*;

fn size(counts: &[u16], categories: usize) -> Result<usize, Error> {
    if categories > 16 {
        return Err(Error::UnsupportedSize);
    }
    if categories < 2 || counts.len() != categories {
        return Err(Error::InvalidInput);
    }
    let n = counts.iter().map(|&x| usize::from(x)).sum::<usize>();
    if n > 512 {
        return Err(Error::UnsupportedSize);
    }
    Ok(n)
}

// Multiply the probability of one ordered sequence by the number of
// interleavings. With reinforcement, successive draws follow a Polya urn.
fn mass(
    b: &mut WorkBudget,
    parameters: &[Rational],
    total: &Rational,
    counts: &[u16],
    reinforced: bool,
) -> Result<Rational, Error> {
    let mut used = 0;
    let mut p = q(1);
    for (a, &count) in parameters.iter().zip(counts) {
        let k = usize::from(count);
        let ways = counts::choose(b, used + k, k)?;
        p = b.multiply_scalar(&p, &ways)?;
        for j in 0..k {
            let factor = if reinforced {
                let top = b.add_scalar(a, &q(j))?;
                let bottom = b.add_scalar(total, &q(used + j))?;
                b.quotient(&top, &bottom)?
            } else {
                a.clone()
            };
            p = b.multiply_scalar(&p, &factor)?;
        }
        used += k;
    }
    require(p.numerator() >= &Integer::zero() && p.numerator() <= p.denominator())?;
    Ok(p)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multinomial {
    pub probability: Rational,
    pub means: Vec<Rational>,
    pub covariance: Vec<Vec<Rational>>,
}

/// Counts must exhaust the specified number of independent trials.
pub fn multinomial(
    ctx: &EvaluationContext,
    trials: u16,
    p: &[Rational],
    counts: &[u16],
) -> Result<Multinomial, Error> {
    let n = size(counts, p.len())?;
    if n != usize::from(trials) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut sum = q(0);
    for x in p {
        probability(ctx, &mut b, x)?;
        sum = b.add_scalar(&sum, x)?;
    }
    if sum != q(1) {
        return Err(Error::InvalidInput);
    }
    let probability = mass(&mut b, p, &sum, counts, false)?;
    let mut means = Vec::new();
    let mut covariance = Vec::new();
    for (i, x) in p.iter().enumerate() {
        let mean = b.multiply_scalar(&q(n), x)?;
        let mut row = Vec::new();
        let mut check = q(0);
        for (j, y) in p.iter().enumerate() {
            let delta = b.subtract_scalar(&q(usize::from(i == j)), y)?;
            let entry = b.multiply_scalar(&mean, &delta)?;
            check = b.add_scalar(&check, &entry)?;
            row.push(entry);
        }
        require(check == q(0))?;
        means.push(mean);
        covariance.push(row);
    }
    Ok(Multinomial {
        probability,
        means,
        covariance,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posterior {
    pub parameters: Vec<Rational>,
    pub means: Vec<Rational>,
    pub variances: Vec<Rational>,
    pub predictive_mass: Rational,
}

/// Condition on observed counts, then predict one future count vector.
/// Both sample sizes are implicit in their respective count totals.
pub fn dirichlet(
    ctx: &EvaluationContext,
    prior: &[Rational],
    observed: &[u16],
    future: &[u16],
) -> Result<Posterior, Error> {
    size(observed, prior.len())?;
    size(future, prior.len())?;
    let mut b = WorkBudget::new(ctx.limits());
    posterior(ctx, &mut b, prior, observed, future)
}

fn posterior(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    prior: &[Rational],
    observed: &[u16],
    future: &[u16],
) -> Result<Posterior, Error> {
    let mut parameters = Vec::new();
    let mut total = q(0);
    for (a, &k) in prior.iter().zip(observed) {
        admit(ctx, b, a)?;
        if a.numerator() <= &Integer::zero() {
            return Err(Error::InvalidInput);
        }
        let updated = b.add_scalar(a, &q(k as usize))?;
        total = b.add_scalar(&total, &updated)?;
        parameters.push(updated);
    }
    let scale = b.add_scalar(&total, &q(1))?;
    let mut means = Vec::new();
    let mut variances = Vec::new();
    let mut sum = q(0);
    for a in &parameters {
        let mean = b.quotient(a, &total)?;
        let other = b.subtract_scalar(&q(1), &mean)?;
        let product = b.multiply_scalar(&mean, &other)?;
        variances.push(b.quotient(&product, &scale)?);
        sum = b.add_scalar(&sum, &mean)?;
        means.push(mean);
    }
    require(sum == q(1))?;
    let predictive_mass = mass(b, &parameters, &total, future, true)?;
    Ok(Posterior {
        parameters,
        means,
        variances,
        predictive_mass,
    })
}

/// IID Bernoulli trials conditional on the unknown success probability.
/// Returns the posterior (including P[J=0]) and all masses indexed by J.
pub fn beta_binomial(
    ctx: &EvaluationContext,
    prior: &[Rational; 2],
    trials: u16,
    successes: u16,
    future: u16,
) -> Result<(Posterior, Vec<Rational>), Error> {
    if successes > trials {
        return Err(Error::InvalidInput);
    }
    if trials > 512 || future > 512 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let data = [successes, trials - successes];
    let fit = posterior(ctx, &mut b, prior, &data, &[0, future])?;
    let mut p = fit.predictive_mass.clone();
    let mut sum = p.clone();
    let mut law = vec![p.clone()];
    let m = usize::from(future);
    for j in 0..m {
        let a = b.add_scalar(&fit.parameters[0], &q(j))?;
        let d = b.add_scalar(&fit.parameters[1], &q(m - j - 1))?;
        let top = b.multiply_scalar(&a, &q(m - j))?;
        let bottom = b.multiply_scalar(&d, &q(j + 1))?;
        let ratio = b.quotient(&top, &bottom)?;
        p = b.multiply_scalar(&p, &ratio)?;
        sum = b.add_scalar(&sum, &p)?;
        law.push(p.clone());
    }
    require(sum == q(1))?;
    Ok((fit, law))
}

#[test]
fn predictive_recurrence_matches_urn() {
    let ctx = EvaluationContext::default();
    let prior = [q(1), q(1)];
    let (fit, law) = beta_binomial(&ctx, &prior, 4, 3, 2).unwrap();
    assert_eq!(fit.means[0], frac(2, 3));
    assert_eq!(fit.variances[0], frac(2, 63));
    assert_eq!(law[2], frac(10, 21));
    for j in 0..=2 {
        let check = dirichlet(&ctx, &prior, &[3, 1], &[j, 2 - j]).unwrap();
        assert_eq!(law[j as usize], check.predictive_mass);
    }
    let p = [frac(1, 2), frac(1, 2), q(0)];
    let model = multinomial(&ctx, 2, &p, &[1, 1, 0]).unwrap();
    assert_eq!(model.probability, frac(1, 2));
    assert_eq!(model.covariance[0][1], frac(-1, 2));
    let impossible = multinomial(&ctx, 1, &p, &[0, 0, 1]).unwrap();
    assert_eq!(impossible.probability, q(0));
    assert_eq!(
        beta_binomial(&ctx, &prior, 1, 2, 0),
        Err(Error::InvalidInput)
    );
}
