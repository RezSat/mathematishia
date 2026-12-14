//! Exact discrete tests. Probability ordering includes all ties.
use super::*;

pub mod confidence;
pub mod fixed_margins;
pub mod multiple;
pub mod student;
use counts::{Urn, binomial_masses};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tails {
    pub lower: Rational,
    pub upper: Rational,
    pub two_sided: Rational,
    pub reject_two_sided: bool,
}

fn tails(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    masses: &[Rational],
    k: usize,
    alpha: &Rational,
) -> Result<Tails, Error> {
    probability(ctx, b, alpha)?;
    if *alpha == q(0) || *alpha == q(1) {
        return Err(Error::InvalidInput);
    }
    let observed = masses.get(k).ok_or(Error::InvalidInput)?;
    let (mut lower, mut upper, mut two_sided) = (q(0), q(0), q(0));
    let mut excluded = q(0);
    for (j, x) in masses.iter().enumerate() {
        require(x.numerator() >= &Integer::zero())?;
        if j <= k {
            lower = b.add_scalar(&lower, x)?;
        }
        if j >= k {
            upper = b.add_scalar(&upper, x)?;
        }
        if le(b, x, observed)? {
            two_sided = b.add_scalar(&two_sided, x)?;
        } else {
            excluded = b.add_scalar(&excluded, x)?;
        }
    }
    let both = b.add_scalar(&lower, &upper)?;
    require(b.subtract_scalar(&both, observed)? == q(1))?;
    require(b.add_scalar(&two_sided, &excluded)? == q(1))?;
    let reject_two_sided = le(b, &two_sided, alpha)?;
    Ok(Tails {
        lower,
        upper,
        two_sided,
        reject_two_sided,
    })
}

/// Null model: n independent trials with common success probability p.
pub fn binomial_test(
    ctx: &EvaluationContext,
    n: usize,
    p: &Rational,
    observed: usize,
    alpha: &Rational,
) -> Result<Tails, Error> {
    if n > 512 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let masses = binomial_masses(ctx, &mut b, n, p)?;
    tails(ctx, &mut b, &masses, observed, alpha)
}

/// Fisher's conditional independence null, fixing both margins.
/// The lower and upper alternatives refer to the top-left count.
pub fn fisher(
    ctx: &EvaluationContext,
    table: [[u32; 2]; 2],
    alpha: &Rational,
) -> Result<Tails, Error> {
    let [[a, b], [c, d]] = table.map(|row| row.map(u64::from));
    let n = a + b + c + d;
    if n > 512 {
        return Err(Error::UnsupportedSize);
    }
    if [a + b, c + d, a + c, b + d].contains(&0) {
        return Err(Error::InvalidInput);
    }
    let urn = Urn {
        population: n as usize,
        successes: (a + c) as usize,
        draws: (a + b) as usize,
    };
    let mut budget = WorkBudget::new(ctx.limits());
    let masses = urn.masses(&mut budget)?;
    tails(ctx, &mut budget, &masses, a as usize, alpha)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pearson {
    pub expected: Vec<Vec<Rational>>,
    pub statistic: Rational,
    pub degrees: usize,
}

/// Independence statistic only. Positive expected counts do not guarantee
/// a good asymptotic chi-square approximation.
pub fn pearson(ctx: &EvaluationContext, table: &[Vec<u32>]) -> Result<Pearson, Error> {
    let r = table.len();
    let c = table.first().map_or(0, Vec::len);
    if r > 16 || c > 16 {
        return Err(Error::UnsupportedSize);
    }
    if r < 2 || c < 2 || table.iter().any(|row| row.len() != c) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut rows = vec![q(0); r];
    let mut cols = vec![q(0); c];
    let mut total = q(0);
    for (i, row) in table.iter().enumerate() {
        for (j, &count) in row.iter().enumerate() {
            let x = q(count as usize);
            admit(ctx, &mut b, &x)?;
            rows[i] = b.add_scalar(&rows[i], &x)?;
            cols[j] = b.add_scalar(&cols[j], &x)?;
        }
        total = b.add_scalar(&total, &rows[i])?;
    }
    if rows.iter().chain(&cols).any(|v| v.numerator().is_zero()) {
        return Err(Error::InvalidInput);
    }
    let mut expected = vec![vec![q(0); c]; r];
    let mut statistic = q(0);
    let mut check = q(0);
    for (i, row) in table.iter().enumerate() {
        for (j, &count) in row.iter().enumerate() {
            let product = b.multiply_scalar(&rows[i], &cols[j])?;
            let e = b.quotient(&product, &total)?;
            let x = q(count as usize);
            let delta = b.subtract_scalar(&x, &e)?;
            let sq = square(&mut b, &delta)?;
            let term = b.quotient(&sq, &e)?;
            statistic = b.add_scalar(&statistic, &term)?;
            let xx = square(&mut b, &x)?;
            let ratio = b.quotient(&xx, &e)?;
            check = b.add_scalar(&check, &ratio)?;
            expected[i][j] = e;
        }
    }
    require(b.subtract_scalar(&check, &total)? == statistic)?;
    Ok(Pearson {
        expected,
        statistic,
        degrees: (r - 1) * (c - 1),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjusted {
    pub bonferroni: Vec<Rational>,
    pub holm: Vec<Rational>,
}

fn scale(b: &mut WorkBudget, p: &Rational, n: usize) -> Result<Rational, Error> {
    let x = b.multiply_scalar(p, &q(n))?;
    Ok(if x.numerator() > x.denominator() {
        q(1)
    } else {
        x
    })
}

pub fn adjust(ctx: &EvaluationContext, values: &[Rational]) -> Result<Adjusted, Error> {
    let n = values.len();
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    if n > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    adjust_with_budget(ctx, &mut b, values)
}

fn adjust_with_budget(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    values: &[Rational],
) -> Result<Adjusted, Error> {
    let n = values.len();
    for p in values {
        probability(ctx, b, p)?;
    }
    let order = sorted(b, values)?;
    let mut bonferroni = vec![q(0); n];
    let mut holm = vec![q(0); n];
    let mut prior = q(0);
    for (rank, i) in order.into_iter().enumerate() {
        bonferroni[i] = scale(b, &values[i], n)?;
        let candidate = scale(b, &values[i], n - rank)?;
        if le(b, &prior, &candidate)? {
            prior = candidate;
        }
        holm[i] = prior.clone();
        require(le(b, &values[i], &holm[i])?)?;
        require(le(b, &holm[i], &bonferroni[i])?)?;
    }
    Ok(Adjusted { bonferroni, holm })
}

#[test]
fn exact_ties() {
    let ctx = EvaluationContext::default();
    let a = frac(1, 20);
    let t = binomial_test(&ctx, 2, &frac(1, 2), 0, &a).unwrap();
    assert_eq!(t.two_sided, frac(1, 2));
    assert_eq!(t.upper, q(1));
    assert!(
        binomial_test(&ctx, 2, &q(0), 1, &a)
            .unwrap()
            .reject_two_sided
    );
    let f = fisher(&ctx, [[2, 0], [0, 2]], &a).unwrap();
    assert_eq!(f.two_sided, frac(1, 3));
    assert_eq!(f.upper, frac(1, 6));
    assert!(fisher(&ctx, [[0, 0], [1, 1]], &a).is_err());
    let p = pearson(&ctx, &[vec![2, 0], vec![0, 2]]).unwrap();
    assert_eq!(p.statistic, q(4));
    let values = [1, 4, 3].map(|n| frac(n, 100));
    let result = adjust(&ctx, &values).unwrap();
    assert_eq!(result.holm, [3, 6, 6].map(|n| frac(n, 100)));
}
