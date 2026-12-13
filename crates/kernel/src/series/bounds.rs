//! Rational bounds for p-series and polynomial Euler-Maclaurin summation.
use super::*;

pub mod classical;
pub mod special;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enclosure {
    pub lower: Rational,
    pub upper: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Convergence {
    HarmonicDivergence,
    Convergent {
        absolute: bool,
        partial: Rational,
        tail: Enclosure,
    },
}

fn power(b: &mut WorkBudget, x: &Rational, mut n: u32) -> Result<Rational, Error> {
    let mut result = q(1);
    let mut base = x.clone();
    while n > 0 {
        if n & 1 != 0 {
            result = b.multiply_scalar(&result, &base)?;
        }
        n >>= 1;
        if n > 0 {
            base = b.multiply_scalar(&base, &base)?;
        }
    }
    Ok(result)
}

/// Sum from index one. In alternating mode the first term is positive.
pub fn p_series(
    ctx: &EvaluationContext,
    p: u32,
    n: usize,
    alternating: bool,
) -> Result<Convergence, Error> {
    if n == 0 || p == 0 {
        return Err(Error::InvalidInput);
    }
    if n > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    b.charge(1)?;
    if p == 1 && !alternating {
        // Each block (2^k, 2^(k+1)] contributes at least 1/2.
        return Ok(Convergence::HarmonicDivergence);
    }
    let mut partial = q(0);
    for i in 1..=n {
        let d = power(&mut b, &q(i), p)?;
        let term = b.quotient(&q(1), &d)?;
        partial = if alternating && i.is_multiple_of(2) {
            b.subtract_scalar(&partial, &term)?
        } else {
            b.add_scalar(&partial, &term)?
        };
    }
    let tail = if alternating {
        let d = power(&mut b, &q(n + 1), p)?;
        let next = b.quotient(&q(1), &d)?;
        if n.is_multiple_of(2) {
            Enclosure {
                lower: q(0),
                upper: next,
            }
        } else {
            Enclosure {
                lower: -next,
                upper: q(0),
            }
        }
    } else {
        // Decreasing integrand sandwiches the tail between adjacent integrals.
        let mut integral = |start| -> Result<Rational, Error> {
            let d = power(&mut b, &q(start), p - 1)?;
            let divisor = b.multiply_scalar(&d, &q((p - 1) as usize))?;
            Ok(b.quotient(&q(1), &divisor)?)
        };
        Enclosure {
            lower: integral(n + 1)?,
            upper: integral(n)?,
        }
    };
    Ok(Convergence::Convergent {
        absolute: p > 1,
        partial,
        tail,
    })
}

fn nonnegative(p: &Poly) -> bool {
    p.coefficients()
        .iter()
        .all(|x| x.numerator() >= &Integer::zero())
}

/// Given a_N and the exact recurrence a_(k+1)=P(k)/Q(k) a_k,
/// bound the absolute sum beginning at N. The sufficient sign test
/// proves inequalities for the entire real ray via shifted coefficients.
/// None means inconclusive, including when q >= 1.
pub fn ratio_bound(
    ctx: &EvaluationContext,
    first: &Rational,
    numerator: &Poly,
    denominator: &Poly,
    start: usize,
    ratio: &Rational,
) -> Result<Option<Rational>, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, first)?;
    admit(ctx, &mut b, ratio)?;
    polynomial(ctx, &mut b, numerator, 16)?;
    polynomial(ctx, &mut b, denominator, 16)?;
    if denominator.is_zero() || ratio.numerator() < &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    if ratio.numerator() >= ratio.denominator() {
        return Ok(None);
    }
    let p = translate(&mut b, numerator, &q(start))?;
    let mut d = translate(&mut b, denominator, &q(start))?;
    if d.coefficients()[0].numerator() < &Integer::zero() {
        d = b.subtract(&Poly::zero(), &d)?;
    }
    if d.coefficients()[0] == q(0) || !nonnegative(&d) {
        return Ok(None);
    }
    let bound = b.multiply(&d, &Poly::new(vec![ratio.clone()]))?;
    if !nonnegative(&b.add(&bound, &p)?) || !nonnegative(&b.subtract(&bound, &p)?) {
        return Ok(None);
    }
    let divisor = b.subtract_scalar(&q(1), ratio)?;
    Ok(Some(b.quotient(&abs(first), &divisor)?))
}

fn abs(x: &Rational) -> Rational {
    if x.numerator() < &Integer::zero() {
        -x
    } else {
        x.clone()
    }
}

pub(super) fn integrate(b: &mut WorkBudget, p: &Poly) -> Result<Poly, Error> {
    let mut coefficients = vec![q(0)];
    for (i, c) in p.coefficients().iter().enumerate() {
        coefficients.push(b.quotient(c, &q(i + 1))?);
    }
    let primitive = Poly::new(coefficients);
    require(b.differentiate(&primitive)? == *p)?;
    Ok(primitive)
}

// B_0=1; B'_j=j B_(j-1) and integral from zero to one zero
// determine the Bernoulli polynomials with B_1(0)=-1/2 uniquely.
fn sequence(b: &mut WorkBudget, n: usize) -> Result<Vec<Poly>, Error> {
    if n > 16 {
        return Err(Error::UnsupportedSize);
    }
    let mut result = vec![Poly::new(vec![q(1)])];
    for j in 1..=n {
        let derivative = b.multiply(&result[j - 1], &Poly::new(vec![q(j)]))?;
        let base = integrate(b, &derivative)?;
        let primitive = integrate(b, &base)?;
        let mean = b.evaluate(&primitive, &q(1))?;
        let next = b.subtract(&base, &Poly::new(vec![mean]))?;
        let hi = b.evaluate(&next, &q(1))?;
        let lo = b.evaluate(&next, &q(0))?;
        require(b.subtract_scalar(&hi, &lo)? == q(usize::from(j == 1)))?;
        require(b.differentiate(&next)? == derivative)?;
        result.push(next);
    }
    Ok(result)
}

pub fn bernoulli(ctx: &EvaluationContext, n: usize) -> Result<Poly, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    b.charge(1)?;
    let mut polys = sequence(&mut b, n)?;
    let p = polys.pop().ok_or(Error::InvalidCertificate)?;
    ctx.check_polynomial(&p)?;
    Ok(p)
}

fn l1(b: &mut WorkBudget, p: &Poly, radius: &Rational) -> Result<Rational, Error> {
    let mut sum = q(0);
    for c in p.coefficients().iter().rev() {
        let term = b.multiply_scalar(&sum, radius)?;
        sum = b.add_scalar(&term, &abs(c))?;
    }
    Ok(sum)
}

pub fn euler_maclaurin(
    ctx: &EvaluationContext,
    f: &Poly,
    low: i32,
    high: i32,
    order: usize,
) -> Result<Enclosure, Error> {
    if low > high || order == 0 {
        return Err(Error::InvalidInput);
    }
    let length = i64::from(high) - i64::from(low);
    if order > 8 || length > 1_000_000 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    polynomial(ctx, &mut b, f, 16)?;
    let a = Rational::from(Integer::from(low));
    let d = Rational::from(Integer::from(high));
    let fa = b.evaluate(f, &a)?;
    if low == high {
        return Ok(Enclosure {
            lower: fa.clone(),
            upper: fa,
        });
    }
    let fd = b.evaluate(f, &d)?;
    let primitive = integrate(&mut b, f)?;
    let right = b.evaluate(&primitive, &d)?;
    let left = b.evaluate(&primitive, &a)?;
    let integral = b.subtract_scalar(&right, &left)?;
    let endpoints = b.add_scalar(&fa, &fd)?;
    let half = b.quotient(&endpoints, &q(2))?;
    let mut sum = b.add_scalar(&integral, &half)?;
    let bernoulli = sequence(&mut b, 2 * order)?;
    let mut derivative = f.clone();
    let mut fact = q(1);
    for (k, poly) in bernoulli.iter().enumerate().skip(1) {
        fact = b.multiply_scalar(&fact, &q(k))?;
        if k.is_multiple_of(2) {
            let at_d = b.evaluate(&derivative, &d)?;
            let at_a = b.evaluate(&derivative, &a)?;
            let diff = b.subtract_scalar(&at_d, &at_a)?;
            let scale = b.quotient(&poly.coefficients()[0], &fact)?;
            let correction = b.multiply_scalar(&diff, &scale)?;
            sum = b.add_scalar(&sum, &correction)?;
        }
        derivative = b.differentiate(&derivative)?;
    }
    // Bound periodic B_2p by coefficient L1 on [0,1], and bound
    // f^(2p) on the full integration interval, not only at integers.
    let radius = q(low.unsigned_abs().max(high.unsigned_abs()) as usize);
    let max_derivative = l1(&mut b, &derivative, &radius)?;
    let periodic = l1(&mut b, &bernoulli[2 * order], &q(1))?;
    let product = b.multiply_scalar(&max_derivative, &periodic)?;
    let scaled = b.multiply_scalar(&product, &q(length as usize))?;
    let error = b.quotient(&scaled, &fact)?;
    Ok(Enclosure {
        lower: b.subtract_scalar(&sum, &error)?,
        upper: b.add_scalar(&sum, &error)?,
    })
}

#[test]
fn bounds_and_endpoints() {
    let c = EvaluationContext::default();
    let p = Poly::new(vec![q(0), q(0), q(1)]);
    let s = euler_maclaurin(&c, &p, 1, 3, 2).unwrap();
    assert_eq!((s.lower, s.upper), (q(14), q(14)));
    let b = bernoulli(&c, 4).unwrap();
    assert_eq!(
        b.coefficients()[0],
        Rational::new((-1).into(), 30.into()).unwrap()
    );
    let Convergence::Convergent { tail, .. } = p_series(&c, 2, 10, false).unwrap() else {
        panic!("expected p-series convergence");
    };
    assert_eq!(tail.lower, Rational::new(1.into(), 11.into()).unwrap());
    assert_eq!(tail.upper, Rational::new(1.into(), 10.into()).unwrap());
    assert_eq!(
        p_series(&c, 1, 1, false),
        Ok(Convergence::HarmonicDivergence)
    );
    let d = Poly::new(vec![q(2), q(2)]);
    let n = Poly::new(vec![q(1), q(1)]);
    let half = Rational::new(1.into(), 2.into()).unwrap();
    assert_eq!(ratio_bound(&c, &q(1), &n, &d, 0, &half), Ok(Some(q(2))));
}

#[test]
fn reject_unproven_ratio_and_check_tail_sign() {
    let c = EvaluationContext::default();
    let d = Poly::new(vec![q(1), -q(1)]);
    let p = Poly::zero();
    assert_eq!(ratio_bound(&c, &q(1), &p, &d, 0, &q(0)), Ok(None));
    assert_eq!(ratio_bound(&c, &q(1), &p, &d, 1, &q(0)), Ok(None));
    let result = p_series(&c, 1, 3, true).unwrap();
    let Convergence::Convergent { absolute, tail, .. } = result else {
        panic!("expected conditional convergence");
    };
    assert!(!absolute);
    assert_eq!(tail.upper, q(0));
    assert_eq!(tail.lower, Rational::new((-1).into(), 4.into()).unwrap());
}
