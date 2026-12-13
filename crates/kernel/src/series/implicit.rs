//! Rational formal branches F(x0+t,y(t)) = 0 modulo t^(N+1).
//! A nonzero partial derivative in y certifies coefficient uniqueness.
//! The finite jet supplies no numerical radius or tail estimate.
use super::*;
use formal::{Series, convolution};

fn substitute(
    b: &mut WorkBudget,
    shifted: &[Poly],
    y: &[Rational],
) -> Result<Vec<Rational>, Error> {
    let mut value = vec![q(0); y.len()];
    for coefficient in shifted.iter().rev() {
        value = convolution(b, &value, y, y.len())?;
        for (entry, x) in value.iter_mut().zip(coefficient.coefficients()) {
            *entry = b.add_scalar(entry, x)?;
        }
    }
    Ok(value)
}

/// Entry j of equation is the polynomial in x multiplying y^j.
pub fn branch(
    ctx: &EvaluationContext,
    equation: &[Poly],
    x0: &Rational,
    y0: &Rational,
    order: usize,
) -> Result<Series, Error> {
    if equation.is_empty() {
        return Err(Error::InvalidInput);
    }
    if order > 64 || equation.len() > 9 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, x0)?;
    admit(ctx, &mut b, y0)?;
    let mut shifted = Vec::new();
    let mut at_center = Vec::new();
    for (j, p) in equation.iter().enumerate() {
        polynomial(ctx, &mut b, p, 8 - j)?;
        shifted.push(translate(&mut b, p, x0)?);
        at_center.push(b.evaluate(p, x0)?);
    }
    let fiber = Poly::new(at_center);
    if b.evaluate(&fiber, y0)? != q(0) {
        return Err(Error::InvalidInput);
    }
    let derivative = b.differentiate(&fiber)?;
    let slope = b.evaluate(&derivative, y0)?;
    if slope == q(0) {
        return Err(Error::UnsupportedAnsatz);
    }
    let mut coefficients = vec![y0.clone()];
    for k in 1..=order {
        coefficients.push(q(0));
        let residual = substitute(&mut b, &shifted, &coefficients)?;
        coefficients[k] = b.quotient(&-&residual[k], &slope)?;
    }
    // Independent evaluation by ascending powers rather than Horner.
    let mut power = vec![q(1)];
    let mut residual = vec![q(0); order + 1];
    for p in &shifted {
        let term = convolution(&mut b, p.coefficients(), &power, order + 1)?;
        for (v, x) in residual.iter_mut().zip(term) {
            *v = b.add_scalar(v, &x)?;
        }
        power = convolution(&mut b, &power, &coefficients, order + 1)?;
    }
    require(residual.iter().all(|x| *x == q(0)))?;
    Ok(Series { coefficients })
}

#[test]
fn both_square_root_branches() {
    let ctx = EvaluationContext::default();
    let x = Poly::new(vec![q(0), -q(1)]);
    let equation = [x, Poly::zero(), Poly::new(vec![q(1)])];
    let positive = branch(&ctx, &equation, &q(1), &q(1), 3).unwrap();
    let negative = branch(&ctx, &equation, &q(1), &-q(1), 3).unwrap();
    let sixteenth = Rational::new(1.into(), 16.into()).unwrap();
    assert_eq!(positive.coefficients[3], sixteenth);
    assert_eq!(negative.coefficients[3], -sixteenth);
    assert_eq!(
        branch(&ctx, &equation, &q(0), &q(0), 2),
        Err(Error::UnsupportedAnsatz)
    );
}
