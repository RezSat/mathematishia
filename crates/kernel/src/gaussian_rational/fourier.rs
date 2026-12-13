//! Continuous Fourier convention exp(-i omega t), without a scaling factor.
use super::*;

pub mod discrete;
pub mod periodic;

/// Transform of t^n exp(-a t) for t >= 0 and zero otherwise.
/// Strictly positive decay makes every integration-by-parts boundary
/// term vanish at infinity. The value is n! / (a + i omega)^(n+1).
pub fn causal(
    ctx: &EvaluationContext,
    n: usize,
    decay: &Rational,
    omega: &Rational,
) -> Result<Complex, Error> {
    if n > 8 {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_rational(decay)?;
    ctx.check_rational(omega)?;
    if decay.numerator() <= &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    let base = Complex {
        re: decay.clone(),
        im: omega.clone(),
    };
    let mut b = base.prepare(ctx)?;
    let inverse = base.reciprocal(&mut b)?;
    let mut result = inverse.clone();
    let mut power = base.clone();
    let mut factorial = z(1, 0);
    for j in 1..=n {
        let factor = z(j as i32, 0);
        factorial = factorial.product(&mut b, &factor)?;
        power = power.product(&mut b, &base)?;
        let scaled = result.product(&mut b, &factor)?;
        result = scaled.product(&mut b, &inverse)?;
    }
    require(result.product(&mut b, &power)? == factorial)?;
    Ok(result)
}

#[test]
fn sign_and_integrability() {
    let ctx = EvaluationContext::default();
    let one = z(1, 0).re;
    let result = causal(&ctx, 1, &one, &one).unwrap();
    assert_eq!(result.re, z(0, 0).re);
    assert_eq!(result.im, Rational::new((-1).into(), 2.into()).unwrap());
    assert_eq!(causal(&ctx, 0, &z(0, 0).re, &one), Err(Error::InvalidInput));
}
