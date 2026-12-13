//! Local coefficients at zero and exact retarded polynomial segments.
use super::*;

fn scaled(b: &mut WorkBudget, p: &Poly, x: &Rational) -> Result<Poly, Error> {
    Ok(b.multiply(p, &constant(x.clone()))?)
}

fn theta(b: &mut WorkBudget, p: &Poly, r: &Rational) -> Result<Poly, Error> {
    let dp = b.differentiate(p)?;
    let xdp = b.multiply(&Poly::new(vec![q(0), q(1)]), &dp)?;
    let rp = scaled(b, p, r)?;
    Ok(b.add(&xdp, &rp)?)
}

/// Formal solution through the requested degree of A y'' + B y' + C y = F.
/// The two initial values are y(0) and y'(0). All four polynomials are
/// in ascending powers of x. The residual vanishes through degree N-2.
pub fn ordinary(
    ctx: &EvaluationContext,
    equation: &[Poly; 4],
    initial: &[Rational; 2],
    degree: usize,
) -> Result<Vec<Rational>, Error> {
    if degree > 128 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for p in equation {
        polynomial(ctx, &mut b, p, 8)?;
    }
    for x in initial {
        admit(ctx, &mut b, x)?;
    }
    let [a, linear, c, forcing] = equation;
    let leading = coefficient(a, 0);
    if degree < 1 || leading == q(0) {
        return Err(Error::InvalidInput);
    }
    let mut y = initial.to_vec();
    for k in 0..degree - 1 {
        let mut rhs = coefficient(forcing, k);
        for (p, order) in [(a, 2), (linear, 1), (c, 0)] {
            for (j, factor) in p.coefficients().iter().enumerate().take(k + 1) {
                let index = k - j + order;
                if index == k + 2 {
                    continue;
                }
                let mut term = b.multiply_scalar(factor, &y[index])?;
                for r in 0..order {
                    term = b.multiply_scalar(&term, &q(index - r))?;
                }
                rhs = b.subtract_scalar(&rhs, &term)?;
            }
        }
        let divisor = b.multiply_scalar(&leading, &q((k + 1) * (k + 2)))?;
        y.push(b.quotient(&rhs, &divisor)?);
    }
    let p = Poly::new(y.clone());
    let dp = b.differentiate(&p)?;
    let ddp = b.differentiate(&dp)?;
    let mut residual = forcing.clone();
    for (factor, derivative) in [(a, ddp), (linear, dp), (c, p)] {
        let term = b.multiply(factor, &derivative)?;
        residual = b.subtract(&residual, &term)?;
    }
    for x in residual.coefficients().iter().take(degree - 1) {
        require(*x == q(0))?;
    }
    Ok(y)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frobenius {
    pub coefficients: Vec<Rational>,
    /// First zero indicial divisor after the initial exponent. No
    /// logarithmic mode or arbitrary coefficient is inserted.
    pub resonance: Option<usize>,
    /// True only if substitution annihilates the entire finite polynomial.
    pub terminates: bool,
}

fn indicial(
    b: &mut WorkBudget,
    exponent: &Rational,
    p: &Poly,
    c: &Poly,
) -> Result<Rational, Error> {
    let shifted = b.subtract_scalar(exponent, &q(1))?;
    let sum = b.add_scalar(&shifted, &coefficient(p, 0))?;
    let product = b.multiply_scalar(exponent, &sum)?;
    Ok(b.add_scalar(&product, &coefficient(c, 0))?)
}

/// x²y'' + x p(x)y' + c(x)y = 0 on x>0. Rational exponent r, c_0=1.
/// Coefficients multiply x^r. Nonterminating results are formal only.
pub fn frobenius(
    ctx: &EvaluationContext,
    p: &Poly,
    c: &Poly,
    r: &Rational,
    degree: usize,
) -> Result<Frobenius, Error> {
    if degree > 64 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    polynomial(ctx, &mut b, p, 8)?;
    polynomial(ctx, &mut b, c, 8)?;
    admit(ctx, &mut b, r)?;
    if indicial(&mut b, r, p, c)? != q(0) {
        return Err(Error::InvalidInput);
    }
    let mut coefficients = vec![q(1)];
    let mut resonance = None;
    for n in 1..=degree {
        let exponent = b.add_scalar(r, &q(n))?;
        let divisor = indicial(&mut b, &exponent, p, c)?;
        if divisor == q(0) {
            resonance = Some(n);
            break;
        }
        let mut sum = q(0);
        for j in 1..=n.min(8) {
            let power = b.add_scalar(r, &q(n - j))?;
            let linear = b.multiply_scalar(&power, &coefficient(p, j))?;
            let weight = b.add_scalar(&linear, &coefficient(c, j))?;
            let term = b.multiply_scalar(&weight, &coefficients[n - j])?;
            sum = b.add_scalar(&sum, &term)?;
        }
        coefficients.push(b.quotient(&-sum, &divisor)?);
    }
    let y = Poly::new(coefficients.clone());
    let first = theta(&mut b, &y, r)?;
    let previous = b.subtract_scalar(r, &q(1))?;
    let second = theta(&mut b, &first, &previous)?;
    let linear = b.multiply(&first, p)?;
    let constant = b.multiply(&y, c)?;
    let sum = b.add(&second, &linear)?;
    let residual = b.add(&sum, &constant)?;
    for x in residual.coefficients().iter().take(coefficients.len()) {
        require(*x == q(0))?;
    }
    Ok(Frobenius {
        coefficients,
        resonance,
        terminates: residual.is_zero(),
    })
}

/// y'(t)=weight*y(t-delay)+forcing(t). History is given in global time
/// on [-delay,0]. Segment k is in global time on [k*delay,(k+1)*delay].
/// Values are continuous at joints. Derivative matching is not assumed.
pub fn delay_steps(
    ctx: &EvaluationContext,
    history: &Poly,
    forcing: &Poly,
    weight: &Rational,
    delay: &Rational,
    count: usize,
) -> Result<Vec<Poly>, Error> {
    if count > 16 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    polynomial(ctx, &mut b, history, 32)?;
    polynomial(ctx, &mut b, forcing, 31)?;
    admit(ctx, &mut b, weight)?;
    admit(ctx, &mut b, delay)?;
    if delay.numerator() <= &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    let mut pieces = Vec::new();
    for k in 0..count {
        let left = b.multiply_scalar(&q(k), delay)?;
        let previous = pieces.last().unwrap_or(history);
        let start = b.evaluate(previous, &left)?;
        let lagged = translate(&mut b, previous, &-delay)?;
        let weighted = scaled(&mut b, &lagged, weight)?;
        let rhs = b.add(&weighted, forcing)?;
        if rhs.coefficients().len() > 32 {
            return Err(Error::UnsupportedSize);
        }
        let primitive = bounds::integrate(&mut b, &rhs)?;
        let value = b.evaluate(&primitive, &left)?;
        let shift = b.subtract_scalar(&start, &value)?;
        let piece = b.add(&primitive, &constant(shift))?;
        require(b.evaluate(&piece, &left)? == start && b.differentiate(&piece)? == rhs)?;
        pieces.push(piece);
    }
    Ok(pieces)
}

#[test]
fn sine_bessel_and_delay() {
    let ctx = EvaluationContext::default();
    let one = constant(q(1));
    let zero = Poly::zero();
    let ode = [one.clone(), zero.clone(), one.clone(), zero.clone()];
    let sine = ordinary(&ctx, &ode, &[q(0), q(1)], 5).unwrap();
    assert_eq!(sine[5], Rational::new(1.into(), 120.into()).unwrap());
    let c = Poly::new(vec![-q(1), q(0), q(1)]);
    let regular = frobenius(&ctx, &one, &c, &q(1), 4).unwrap();
    let expected = Rational::new(1.into(), 192.into()).unwrap();
    assert_eq!(regular.coefficients[4], expected);
    assert!(!regular.terminates);
    let singular = frobenius(&ctx, &one, &c, &-q(1), 4).unwrap();
    assert_eq!(singular.resonance, Some(2));
    let parts = delay_steps(&ctx, &one, &zero, &q(1), &q(1), 2).unwrap();
    let half = Rational::new(1.into(), 2.into()).unwrap();
    let intercept = Rational::new(3.into(), 2.into()).unwrap();
    assert_eq!(parts[1].coefficients(), &[intercept, q(0), half]);
}
