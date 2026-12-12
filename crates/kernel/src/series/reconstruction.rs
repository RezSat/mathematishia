//! Padé reconstruction and rational antidifference certificates.
use super::*;
use crate::LinearSystemSolution;
use crate::linear_certificates::{self, System};

fn system(b: &mut WorkBudget, a: &[Vec<Rational>], rhs: &[Rational]) -> Result<System, Error> {
    linear_certificates::solve_rows(b, a, rhs).map_err(|e| match e {
        linear_certificates::Error::Evaluation(e) => Error::Evaluation(e),
        _ => Error::InvalidCertificate,
    })
}

fn particular(s: &System) -> Option<&[Rational]> {
    match &s.solution {
        LinearSystemSolution::Inconsistent => None,
        LinearSystemSolution::Unique(x) => Some(x),
        LinearSystemSolution::Infinite { particular, .. } => Some(particular),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fraction {
    pub numerator: Poly,
    pub denominator: Poly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pade {
    Approximant(Fraction),
    /// Certified inconsistent coefficient system for Q(0)=1.
    NoNormalized(Box<System>),
}

fn coefficient(c: &[Rational], i: usize) -> Rational {
    c.get(i).cloned().unwrap_or_else(|| q(0))
}

/// Formal agreement through order m+n only; no global analytic bound.
pub fn pade(ctx: &EvaluationContext, c: &[Rational], m: usize, n: usize) -> Result<Pade, Error> {
    if m > 16 || n > 16 {
        return Err(Error::UnsupportedSize);
    }
    let len = m + n + 1;
    if c.len() != len {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for x in c {
        admit(ctx, &mut b, x)?;
    }
    let mut d = vec![q(1)];
    if n != 0 {
        let mut rows = Vec::new();
        let mut rhs = Vec::new();
        for k in m + 1..len {
            let mut row = Vec::new();
            for j in 1..=n {
                row.push(if k >= j { c[k - j].clone() } else { q(0) });
            }
            rows.push(row);
            rhs.push(-&c[k]);
        }
        let proof = system(&mut b, &rows, &rhs)?;
        let Some(x) = particular(&proof) else {
            return Ok(Pade::NoNormalized(Box::new(proof)));
        };
        d.extend_from_slice(x);
    }
    let mut product = formal::convolution(&mut b, c, &d, len)?;
    require(product[m + 1..].iter().all(|x| *x == q(0)))?;
    product.truncate(m + 1);
    let num = Poly::new(product);
    let den = Poly::new(d);
    let gcd = b.gcd(&num, &den)?;
    let reduced_num = b.divide_exact(&num, &gcd)?;
    let reduced_den = b.divide_exact(&den, &gcd)?;
    let scale = b.quotient(&q(1), &reduced_den.coefficients()[0])?;
    let unit = Poly::new(vec![scale]);
    let numerator = b.multiply(&reduced_num, &unit)?;
    let denominator = b.multiply(&reduced_den, &unit)?;
    require(denominator.coefficients()[0] == q(1))?;
    require(numerator.degree().is_none_or(|k| k <= m))?;
    require(denominator.degree().is_some_and(|k| k <= n))?;
    for k in 0..len {
        let mut sum = q(0);
        for (j, y) in denominator.coefficients().iter().enumerate().take(k + 1) {
            let term = b.multiply_scalar(y, &c[k - j])?;
            sum = b.add_scalar(&sum, &term)?;
        }
        require(sum == coefficient(numerator.coefficients(), k))?;
    }
    Ok(Pade::Approximant(Fraction {
        numerator,
        denominator,
    }))
}

fn fraction(ctx: &EvaluationContext, b: &mut WorkBudget, f: &Fraction) -> Result<(), Error> {
    polynomial(ctx, b, &f.numerator, 16)?;
    polynomial(ctx, b, &f.denominator, 16)?;
    if f.denominator.is_zero() {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn value(b: &mut WorkBudget, f: &Fraction, x: &Rational) -> Result<Rational, Error> {
    let p = b.evaluate(&f.numerator, x)?;
    let d = b.evaluate(&f.denominator, x)?;
    Ok(b.quotient(&p, &d)?)
}

fn difference(
    b: &mut WorkBudget,
    numerator: &Poly,
    denominator: &Poly,
    shifted: &Poly,
) -> Result<Poly, Error> {
    let next = translate(b, numerator, &q(1))?;
    let left = b.multiply(&next, denominator)?;
    let right = b.multiply(numerator, shifted)?;
    Ok(b.subtract(&left, &right)?)
}

fn checked_sum(
    b: &mut WorkBudget,
    f: &Fraction,
    g: &Fraction,
    low: i32,
    high: i32,
) -> Result<Rational, Error> {
    if high < low {
        return Ok(q(0));
    }
    if i64::from(high) - i64::from(low) >= 4096 {
        return Err(Error::UnsupportedSize);
    }
    let shifted = translate(b, &g.denominator, &q(1))?;
    let delta = difference(b, &g.numerator, &g.denominator, &shifted)?;
    let left = b.multiply(&delta, &f.denominator)?;
    let product = b.multiply(&g.denominator, &shifted)?;
    let right = b.multiply(&product, &f.numerator)?;
    require(left == right)?;
    // Exhaustive integer membership on the bounded range preserves
    // uncancelled exclusions without rejecting poles between integers.
    let end = i64::from(high) + 1;
    for k in i64::from(low)..=end {
        let x = Rational::from(Integer::from(k));
        if b.evaluate(&g.denominator, &x)?.numerator().is_zero()
            || (k != end && b.evaluate(&f.denominator, &x)?.numerator().is_zero())
        {
            return Err(Error::InvalidInput);
        }
    }
    let top = value(b, g, &Rational::from(Integer::from(end)))?;
    let bottom = value(b, g, &Rational::from(Integer::from(low)))?;
    Ok(b.subtract_scalar(&top, &bottom)?)
}

pub fn telescope(
    ctx: &EvaluationContext,
    summand: &Fraction,
    primitive: &Fraction,
    low: i32,
    high: i32,
) -> Result<Rational, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    fraction(ctx, &mut b, summand)?;
    fraction(ctx, &mut b, primitive)?;
    checked_sum(&mut b, summand, primitive, low, high)
}

/// Search only the prescribed denominator and numerator degree <= 8.
/// Failure is local to this ansatz, never a nonexistence theorem.
pub fn search(
    ctx: &EvaluationContext,
    f: &Fraction,
    denominator: &Poly,
    low: i32,
    high: i32,
) -> Result<(Fraction, Rational), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    fraction(ctx, &mut b, f)?;
    polynomial(ctx, &mut b, denominator, 16)?;
    if denominator.is_zero() {
        return Err(Error::InvalidInput);
    }
    let shifted = translate(&mut b, denominator, &q(1))?;
    let common = b.multiply(denominator, &shifted)?;
    let rhs = b.multiply(&common, &f.numerator)?;
    let mut columns = Vec::new();
    let mut len = rhs.coefficients().len().max(1);
    for i in 0..=8 {
        let mut monomial = vec![q(0); i + 1];
        monomial[i] = q(1);
        let delta = difference(&mut b, &Poly::new(monomial), denominator, &shifted)?;
        let col = b.multiply(&delta, &f.denominator)?;
        len = len.max(col.coefficients().len());
        columns.push(col);
    }
    let mut rows = Vec::new();
    let mut target = Vec::new();
    for i in 0..len {
        let row = columns
            .iter()
            .map(|p| coefficient(p.coefficients(), i))
            .collect();
        rows.push(row);
        target.push(coefficient(rhs.coefficients(), i));
    }
    let proof = system(&mut b, &rows, &target)?;
    let x = particular(&proof).ok_or(Error::UnsupportedAnsatz)?;
    let primitive = Fraction {
        numerator: Poly::new(x.to_vec()),
        denominator: denominator.clone(),
    };
    let sum = checked_sum(&mut b, f, &primitive, low, high)?;
    Ok((primitive, sum))
}

#[test]
fn formal_and_finite() {
    let c = EvaluationContext::default();
    let half = Rational::new(1.into(), 2.into()).unwrap();
    let terms = [q(1), q(1), half.clone()];
    let Pade::Approximant(r) = pade(&c, &terms, 1, 1).unwrap() else {
        panic!("expected normalized approximant");
    };
    assert_eq!(r.denominator.coefficients(), [q(1), -half]);
    let bad = pade(&c, &[q(0), q(1)], 0, 1).unwrap();
    assert!(matches!(bad, Pade::NoNormalized(_)));
    let f = Fraction {
        numerator: Poly::new(vec![q(1)]),
        denominator: Poly::new(vec![q(0), q(1), q(1)]),
    };
    let x = Poly::new(vec![q(0), q(1)]);
    let (g, answer) = search(&c, &f, &x, 1, 3).unwrap();
    assert_eq!(answer, Rational::new(3.into(), 4.into()).unwrap());
    assert!(telescope(&c, &f, &g, 0, 3).is_err());
    assert_eq!(telescope(&c, &f, &g, 2, 1), Ok(q(0)));
}

#[test]
fn original_exclusions_survive_cancellation() {
    let c = EvaluationContext::default();
    let one = Poly::new(vec![q(1)]);
    let x = Poly::new(vec![q(0), q(1)]);
    let f = Fraction {
        numerator: x.clone(),
        denominator: x.clone(),
    };
    let g = Fraction {
        numerator: x.clone(),
        denominator: one.clone(),
    };
    assert_eq!(telescope(&c, &f, &g, 0, 1), Err(Error::InvalidInput));
    assert_eq!(telescope(&c, &f, &g, 1, 2), Ok(q(2)));
    let pole = Fraction {
        numerator: Poly::new(vec![q(0), q(0), q(1)]),
        denominator: x,
    };
    assert_eq!(telescope(&c, &f, &pole, -2, -1), Err(Error::InvalidInput));
    assert_eq!(pade(&c, &[], usize::MAX, 1), Err(Error::UnsupportedSize));
}
