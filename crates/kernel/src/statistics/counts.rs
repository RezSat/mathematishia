//! Factorials, permutations and combinations without floating arithmetic.
use super::*;

fn bound(n: i32, cap: i32) -> Result<usize, Error> {
    if n < 0 {
        Err(Error::InvalidInput)
    } else if n > cap {
        Err(Error::UnsupportedSize)
    } else {
        Ok(n as usize)
    }
}

pub fn factorial(ctx: &EvaluationContext, n: i32) -> Result<Integer, Error> {
    permutations(ctx, bound(n, 256)? as i32, n)
}

pub fn permutations(ctx: &EvaluationContext, n: i32, r: i32) -> Result<Integer, Error> {
    let n = bound(n, 512)?;
    if r < 0 || r as usize > n {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut product = b.add_scalar(&q(0), &q(1))?;
    for i in 0..r as usize {
        product = b.multiply_scalar(&product, &q(n - i))?;
    }
    let mut check = product.clone();
    for i in n - r as usize + 1..=n {
        check = b.quotient(&check, &q(i))?;
        require(check.denominator().is_one())?;
    }
    require(check == q(1))?;
    Ok(product.numerator().clone())
}

pub(super) fn choose(b: &mut WorkBudget, n: usize, k: usize) -> Result<Rational, Error> {
    if k > n {
        return Ok(q(0));
    }
    let mut c = q(1);
    for i in 1..=k.min(n - k) {
        let product = b.multiply_scalar(&c, &q(n + 1 - i))?;
        c = b.quotient(&product, &q(i))?;
        require(c.denominator().is_one())?;
    }
    Ok(c)
}

pub fn combinations(ctx: &EvaluationContext, n: i32, k: i32) -> Result<Integer, Error> {
    let n = bound(n, 256)?;
    let mut b = WorkBudget::new(ctx.limits());
    b.charge(1)?;
    if k < 0 || k as usize > n {
        return Ok(Integer::zero());
    }
    let k = (k as usize).min(n - k as usize);
    let c = choose(&mut b, n, k)?;
    let mut row = vec![q(0); k + 1];
    row[0] = b.add_scalar(&q(0), &q(1))?;
    for i in 1..=n {
        for j in (1..=k.min(i)).rev() {
            row[j] = b.add_scalar(&row[j], &row[j - 1])?;
        }
    }
    require(row[k] == c)?;
    Ok(c.numerator().clone())
}

/// Probability mass and inclusive CDF at a signed support index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    pub mass: Rational,
    pub cumulative: Rational,
}

fn point(b: &mut WorkBudget, masses: &[Rational], k: i64) -> Result<Point, Error> {
    let mut cumulative = q(0);
    let mut mass = q(0);
    let mut total = q(0);
    for (i, p) in masses.iter().enumerate() {
        require(p.numerator() >= &Integer::zero() && p.numerator() <= p.denominator())?;
        total = b.add_scalar(&total, p)?;
        if i as i64 <= k {
            cumulative = total.clone();
            if i as i64 == k {
                mass = p.clone();
            }
        }
    }
    require(total == q(1))?;
    Ok(Point { mass, cumulative })
}

pub(super) fn binomial_masses(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    p: &Rational,
) -> Result<Vec<Rational>, Error> {
    probability(ctx, b, p)?;
    b.charge((n + 1) as u64)?;
    let mut masses = vec![q(0); n + 1];
    if *p == q(0) || *p == q(1) || n == 0 {
        masses[if *p == q(1) { n } else { 0 }] = q(1);
        return Ok(masses);
    }
    let failure = b.subtract_scalar(&q(1), p)?;
    let mut value = q(1);
    for _ in 0..n {
        value = b.multiply_scalar(&value, &failure)?;
    }
    masses[0] = value;
    let odds = b.quotient(p, &failure)?;
    for k in 1..=n {
        let ratio = b.quotient(&q(n - k + 1), &q(k))?;
        let next = b.multiply_scalar(&masses[k - 1], &ratio)?;
        masses[k] = b.multiply_scalar(&next, &odds)?;
    }
    Ok(masses)
}

pub fn binomial(ctx: &EvaluationContext, n: i32, p: &Rational, k: i64) -> Result<Point, Error> {
    let n = bound(n, 128)?;
    let mut b = WorkBudget::new(ctx.limits());
    let masses = binomial_masses(ctx, &mut b, n, p)?;
    let result = point(&mut b, &masses, k)?;
    if (0..=n as i64).contains(&k) {
        let failure = b.subtract_scalar(&q(1), p)?;
        let mut expected = choose(&mut b, n, k as usize)?;
        for i in 0..n {
            let factor = if i < k as usize { p } else { &failure };
            expected = b.multiply_scalar(&expected, factor)?;
        }
        require(expected == result.mass)?;
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Urn {
    pub population: usize,
    pub successes: usize,
    pub draws: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hypergeometric {
    pub point: Point,
    pub mean: Rational,
    pub variance: Rational,
    pub quantile: usize,
}

impl Urn {
    pub(super) fn masses(&self, b: &mut WorkBudget) -> Result<Vec<Rational>, Error> {
        let (n, s, d) = (self.population, self.successes, self.draws);
        if n > 512 {
            return Err(Error::UnsupportedSize);
        }
        if n == 0 || d > n || s > n {
            return Err(Error::InvalidInput);
        }
        b.charge((d + 1) as u64)?;
        let mut masses = vec![q(0); d + 1];
        let denom = choose(b, n, d)?;
        let mut count = q(0);
        let low = d.saturating_sub(n - s);
        for (k, slot) in masses.iter_mut().enumerate().take(d.min(s) + 1).skip(low) {
            let yes = choose(b, s, k)?;
            let no = choose(b, n - s, d - k)?;
            let ways = b.multiply_scalar(&yes, &no)?;
            count = b.add_scalar(&count, &ways)?;
            *slot = b.quotient(&ways, &denom)?;
        }
        require(count == denom)?;
        Ok(masses)
    }

    /// Inverse CDF, with level zero selecting the minimum support point.
    pub fn evaluate(
        &self,
        ctx: &EvaluationContext,
        k: i64,
        level: &Rational,
    ) -> Result<Hypergeometric, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        probability(ctx, &mut b, level)?;
        let masses = self.masses(&mut b)?;
        let point = point(&mut b, &masses, k)?;
        let (n, s, d) = (self.population, self.successes, self.draws);
        let p = b.quotient(&q(s), &q(n))?;
        let mean = b.multiply_scalar(&q(d), &p)?;
        let variance = if n == 1 {
            q(0)
        } else {
            let f = b.quotient(&q(n - d), &q(n - 1))?;
            let miss = b.subtract_scalar(&q(1), &p)?;
            let v = b.multiply_scalar(&mean, &miss)?;
            b.multiply_scalar(&v, &f)?
        };
        let mut sum = q(0);
        let mut quantile = None;
        let mut centered = q(0);
        let mut first = q(0);
        for (i, x) in masses.iter().enumerate() {
            if x.numerator().is_zero() {
                continue;
            }
            let y = b.multiply_scalar(x, &q(i))?;
            first = b.add_scalar(&first, &y)?;
            let delta = b.subtract_scalar(&q(i), &mean)?;
            let sq = square(&mut b, &delta)?;
            let term = b.multiply_scalar(x, &sq)?;
            centered = b.add_scalar(&centered, &term)?;
            sum = b.add_scalar(&sum, x)?;
            if quantile.is_none() && le(&mut b, level, &sum)? {
                quantile = Some(i);
            }
        }
        require(first == mean && centered == variance)?;
        Ok(Hypergeometric {
            point,
            mean,
            variance,
            quantile: quantile.ok_or(Error::InvalidCertificate)?,
        })
    }
}

#[test]
fn exact_counts() {
    let c = EvaluationContext::default();
    assert_eq!(factorial(&c, 0), Ok(Integer::one()));
    assert_eq!(permutations(&c, 5, 3), Ok(60.into()));
    assert_eq!(combinations(&c, 10, 3), Ok(120.into()));
    assert_eq!(combinations(&c, 4, -1), Ok(Integer::zero()));
    assert!(factorial(&c, 257).is_err());
    let t = binomial(&c, 3, &frac(1, 2), 1).unwrap();
    assert_eq!(t.mass, frac(3, 8));
    assert_eq!(t.cumulative, frac(1, 2));
    assert_eq!(binomial(&c, 0, &q(1), 0).unwrap().mass, q(1));
    assert_eq!(binomial(&c, 5, &q(0), -1).unwrap().cumulative, q(0));
    assert!(binomial(&c, 1, &q(2), 0).is_err());
    let urn = Urn {
        population: 5,
        successes: 2,
        draws: 2,
    };
    let h = urn.evaluate(&c, 1, &frac(9, 10)).unwrap();
    assert_eq!(h.point.mass, frac(3, 5));
    assert_eq!(h.quantile, 1);
    assert_eq!(h.variance, frac(9, 25));
}
