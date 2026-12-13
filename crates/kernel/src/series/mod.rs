//! Finite, formal and convergent series have separate contracts.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, RationalPolynomial as Poly};
use mathema::{Integer, Rational};

pub mod analytic;
pub mod bounds;
pub mod differential;
pub mod formal;
pub mod implicit;
pub mod interpolation;
pub mod reconstruction;
pub mod recurrence;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    InvalidCertificate,
    UnsupportedSize,
    UnsupportedAnsatz,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

fn require(ok: bool) -> Result<(), Error> {
    ok.then_some(()).ok_or(Error::InvalidCertificate)
}

fn q(x: usize) -> Rational {
    Rational::from(Integer::from(x as u64))
}

fn admit(ctx: &EvaluationContext, b: &mut WorkBudget, x: &Rational) -> Result<(), Error> {
    ctx.check_rational(x)?;
    b.add_scalar(&q(0), x)?;
    Ok(())
}

fn polynomial(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    p: &Poly,
    cap: usize,
) -> Result<(), Error> {
    if p.degree().is_some_and(|d| d > cap) {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_polynomial(p)?;
    b.charge(1)?;
    for x in p.coefficients() {
        admit(ctx, b, x)?;
    }
    Ok(())
}

fn translate(b: &mut WorkBudget, p: &Poly, center: &Rational) -> Result<Poly, Error> {
    let linear = Poly::new(vec![center.clone(), q(1)]);
    let mut result = Poly::zero();
    for c in p.coefficients().iter().rev() {
        let product = b.multiply(&result, &linear)?;
        result = b.add(&product, &Poly::new(vec![c.clone()]))?;
    }
    Ok(result)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taylor {
    /// Coefficients in powers of x-center, including zeros through order.
    pub coefficients: Vec<Rational>,
    /// Exact omitted polynomial in the same shifted variable.
    pub remainder: Poly,
}

pub fn taylor(
    ctx: &EvaluationContext,
    p: &Poly,
    center: &Rational,
    order: usize,
) -> Result<Taylor, Error> {
    if order > 32 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    polynomial(ctx, &mut b, p, 32)?;
    admit(ctx, &mut b, center)?;
    let shifted = translate(&mut b, p, center)?;
    let mut coefficients = shifted.coefficients().to_vec();
    coefficients.resize(order + 1, q(0));
    let prefix = Poly::new(coefficients.clone());
    let remainder = b.subtract(&shifted, &prefix)?;
    let full = b.add(&prefix, &remainder)?;
    require(translate(&mut b, &full, &(-center))? == *p)?;
    require(
        remainder
            .coefficients()
            .iter()
            .take(order + 1)
            .all(|x| *x == q(0)),
    )?;
    Ok(Taylor {
        coefficients,
        remainder,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sum {
    /// G(0)=0 and G(x+1)-G(x)=p(x).
    pub antidifference: Poly,
    pub inclusive: Rational,
}

pub fn finite_sum(
    ctx: &EvaluationContext,
    p: &Poly,
    low: &Integer,
    high: &Integer,
) -> Result<Sum, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    polynomial(ctx, &mut b, p, 16)?;
    for x in [low, high] {
        if x.bit_len()
            > ctx
                .limits()
                .max_scalar_bits
                .min(ctx.limits().max_intermediate_scalar_bits)
        {
            return Err(Error::UnsupportedSize);
        }
    }
    let mut antidifference = Poly::zero();
    let mut residual = p.clone();
    while let Some(d) = residual.degree() {
        let mut c = vec![q(0); d + 2];
        c[d + 1] = b.quotient(&residual.coefficients()[d], &q(d + 1))?;
        let term = Poly::new(c);
        let shifted = translate(&mut b, &term, &q(1))?;
        let delta = b.subtract(&shifted, &term)?;
        residual = b.subtract(&residual, &delta)?;
        require(residual.degree().is_none_or(|k| k < d))?;
        antidifference = b.add(&antidifference, &term)?;
    }
    require(b.evaluate(&antidifference, &q(0))? == q(0))?;
    // Difference degree is at most deg p. Values at d+1 points suffice.
    for i in 0..=p.degree().unwrap_or(0) {
        let end = b.evaluate(&antidifference, &q(i + 1))?;
        let start = b.evaluate(&antidifference, &q(i))?;
        require(b.subtract_scalar(&end, &start)? == b.evaluate(p, &q(i))?)?;
    }
    let inclusive = if high < low {
        q(0)
    } else {
        let after = b.add_scalar(&Rational::from(high.clone()), &q(1))?;
        let right = b.evaluate(&antidifference, &after)?;
        let left = b.evaluate(&antidifference, &Rational::from(low.clone()))?;
        b.subtract_scalar(&right, &left)?
    };
    Ok(Sum {
        antidifference,
        inclusive,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Geometric {
    Divergent,
    Converges { sum: Rational, tail: Rational },
}

/// Sum from k=0 and the tail beginning at k=n, with r^0=1.
pub fn geometric(
    ctx: &EvaluationContext,
    a: &Rational,
    ratio: &Rational,
    n: u32,
) -> Result<Geometric, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, a)?;
    admit(ctx, &mut b, ratio)?;
    if *a == q(0) {
        return Ok(Geometric::Converges {
            sum: q(0),
            tail: q(0),
        });
    }
    if ratio.numerator() >= ratio.denominator() || *ratio.numerator() <= -ratio.denominator() {
        return Ok(Geometric::Divergent);
    }
    let denom = b.subtract_scalar(&q(1), ratio)?;
    let sum = b.quotient(a, &denom)?;
    let mut tail = sum.clone();
    let mut power = ratio.clone();
    let mut k = n;
    while k != 0 {
        if k & 1 != 0 {
            tail = b.multiply_scalar(&tail, &power)?;
        }
        k >>= 1;
        if k != 0 {
            power = b.multiply_scalar(&power, &power)?;
        }
    }
    require(b.multiply_scalar(&denom, &sum)? == *a)?;
    Ok(Geometric::Converges { sum, tail })
}

fn factorial(b: &mut WorkBudget, n: usize) -> Result<Rational, Error> {
    let mut value = b.add_scalar(&q(0), &q(1))?;
    for i in 2..=n {
        value = b.multiply_scalar(&value, &q(i))?;
    }
    Ok(value)
}

pub fn gamma(ctx: &EvaluationContext, n: usize) -> Result<Integer, Error> {
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    if n > 64 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let value = factorial(&mut b, n - 1)?;
    let mut check = value.clone();
    for i in 2..n {
        check = b.quotient(&check, &q(i))?;
    }
    require(check == q(1))?;
    Ok(value.numerator().clone())
}

pub fn beta(ctx: &EvaluationContext, m: usize, n: usize) -> Result<Rational, Error> {
    if m == 0 || n == 0 {
        return Err(Error::InvalidInput);
    }
    if m > 64 || n > 64 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let x = factorial(&mut b, m - 1)?;
    let y = factorial(&mut b, n - 1)?;
    let denom = factorial(&mut b, m + n - 1)?;
    let product = b.multiply_scalar(&x, &y)?;
    let result = b.quotient(&product, &denom)?;
    // Expand t^(m-1)(1-t)^(n-1) and integrate each monomial on [0,1].
    let mut sum = q(0);
    let mut coefficient = q(1);
    for j in 0..n {
        let term = b.quotient(&coefficient, &q(m + j))?;
        sum = b.add_scalar(&sum, &term)?;
        let scaled = b.multiply_scalar(&coefficient, &q(n - 1 - j))?;
        coefficient = b.quotient(&(-scaled), &q(j + 1))?;
    }
    require(sum == result)?;
    Ok(result)
}

#[test]
fn finite_identities() {
    let c = EvaluationContext::default();
    let cube = Poly::new(vec![q(0), q(0), q(0), q(1)]);
    let s = taylor(&c, &cube, &q(2), 2).unwrap();
    assert_eq!(s.coefficients, [8, 12, 6].map(q));
    assert_eq!(s.remainder, cube);
    let sum = finite_sum(&c, &cube, &(-2).into(), &3.into()).unwrap();
    assert_eq!(sum.inclusive, q(27));
    assert_eq!(gamma(&c, 5), Ok(24.into()));
    assert_eq!(
        beta(&c, 2, 3).unwrap(),
        Rational::new(1.into(), 12.into()).unwrap()
    );
    assert_eq!(geometric(&c, &q(1), &(-q(1)), 0), Ok(Geometric::Divergent));
    assert!(matches!(
        geometric(&c, &q(0), &q(2), 8),
        Ok(Geometric::Converges { .. })
    ));
}
