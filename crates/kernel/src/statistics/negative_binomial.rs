//! Failures before the r-th independent success. The geometric convention
//! is r=1 and support starts at zero.
use super::*;
use counts::{Point, choose};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quantile {
    Finite(usize),
    Infinity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Distribution {
    pub point: Point,
    pub mean: Rational,
    pub variance: Rational,
    pub quantile: Quantile,
}

pub fn evaluate(
    ctx: &EvaluationContext,
    r: usize,
    p: &Rational,
    k: i64,
    level: &Rational,
) -> Result<Distribution, Error> {
    if r > 64 || k > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    probability(ctx, &mut b, p)?;
    probability(ctx, &mut b, level)?;
    if r == 0 || *p == q(0) || *level == q(0) {
        return Err(Error::InvalidInput);
    }
    let miss = b.subtract_scalar(&q(1), p)?;
    let failures = b.multiply_scalar(&q(r), &miss)?;
    let mean = b.quotient(&failures, p)?;
    let variance = b.quotient(&mean, p)?;
    let mut point = Point {
        mass: q(0),
        cumulative: q(0),
    };
    if *p == q(1) {
        if k >= 0 {
            point.cumulative = q(1);
            if k == 0 {
                point.mass = q(1);
            }
        }
        return Ok(Distribution {
            point,
            mean,
            variance,
            quantile: Quantile::Finite(0),
        });
    }
    let mut quantile = (*level == q(1)).then_some(Quantile::Infinity);
    let mut base = q(1);
    for _ in 0..r {
        base = b.multiply_scalar(&base, p)?;
    }
    let mut mass = base.clone();
    let mut cumulative = q(0);
    for j in 0..=4096 {
        if j > 0 {
            let ratio = b.quotient(&q(j + r - 1), &q(j))?;
            let scaled = b.multiply_scalar(&mass, &ratio)?;
            mass = b.multiply_scalar(&scaled, &miss)?;
        }
        let previous = cumulative;
        cumulative = b.add_scalar(&previous, &mass)?;
        require(mass.numerator() > &Integer::zero())?;
        require(cumulative.numerator() < cumulative.denominator())?;
        let crosses = quantile.is_none() && le(&mut b, level, &cumulative)?;
        if crosses {
            require(!le(&mut b, level, &previous)?)?;
            quantile = Some(Quantile::Finite(j));
        }
        if crosses || j as i64 == k {
            let ways = choose(&mut b, j + r - 1, j)?;
            let mut expected = b.multiply_scalar(&ways, &base)?;
            for _ in 0..j {
                expected = b.multiply_scalar(&expected, &miss)?;
            }
            require(expected == mass)?;
        }
        if j as i64 == k {
            point = Point {
                mass: mass.clone(),
                cumulative: cumulative.clone(),
            };
        }
        if j as i64 >= k && quantile.is_some() {
            break;
        }
    }
    Ok(Distribution {
        point,
        mean,
        variance,
        quantile: quantile.ok_or(Error::UnsupportedSize)?,
    })
}

#[test]
fn failure_indexing() {
    let ctx = EvaluationContext::default();
    let half = frac(1, 2);
    let d = evaluate(&ctx, 2, &half, 1, &half).unwrap();
    assert_eq!(d.point.mass, frac(1, 4));
    assert_eq!(d.point.cumulative, half);
    assert_eq!(d.quantile, Quantile::Finite(1));
    assert_eq!((d.mean, d.variance), (q(2), q(4)));
    let g = evaluate(&ctx, 1, &half, -1, &q(1)).unwrap();
    assert_eq!(g.quantile, Quantile::Infinity);
    assert_eq!(g.point.mass, q(0));
    let a = evaluate(&ctx, 3, &q(1), 0, &q(1)).unwrap();
    assert_eq!(a.quantile, Quantile::Finite(0));
    assert!(evaluate(&ctx, 1, &q(0), 0, &half).is_err());
}
