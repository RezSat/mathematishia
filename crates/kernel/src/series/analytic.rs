//! Analytic certificates for rational functions expanded at zero.
use super::*;
use crate::series::reconstruction::Fraction;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Radius {
    Entire,
    /// All roots of the reduced binomial have modulus R, R^degree = value.
    ExactPower {
        degree: usize,
        value: Rational,
    },
    /// No complex zero of the reduced denominator in this closed disk.
    AtLeast(Rational),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expansion {
    pub radius: Radius,
    pub coefficients: Vec<Rational>,
    /// Coprime numerator P and denominator Q.
    pub reduced: Fraction,
    /// P - QT = z^(order+1) residual.
    pub residual: Poly,
    pub original_denominator: Poly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Point {
    SourceExcluded,
    OutsideCertifiedDisk,
    Inside { sum: Rational, remainder: Rational },
}

fn magnitude(x: &Rational) -> Rational {
    if x.numerator() < &Integer::zero() {
        -x
    } else {
        x.clone()
    }
}

fn radius(b: &mut WorkBudget, d: &Poly) -> Result<Radius, Error> {
    let degree = d.degree().ok_or(Error::InvalidInput)?;
    if degree == 0 {
        return Ok(Radius::Entire);
    }
    let c = d.coefficients();
    let a = magnitude(&c[0]);
    if c[1..degree].iter().all(|x| *x == q(0)) {
        return Ok(Radius::ExactPower {
            degree,
            value: b.quotient(&a, &magnitude(&c[degree]))?,
        });
    }
    // On |z| <= a/(a+s) < 1 the nonconstant terms have absolute
    // sum <= s*a/(a+s) < a, with s the sum of their magnitudes.
    let mut total = a.clone();
    for x in &c[1..] {
        total = b.add_scalar(&total, &magnitude(x))?;
    }
    Ok(Radius::AtLeast(b.quotient(&a, &total)?))
}

/// Point evaluation is for the original source. Removable holes remain
/// excluded even when the reduced continuation is an entire function.
pub fn expand(
    ctx: &EvaluationContext,
    source: &Fraction,
    order: usize,
    at: &Rational,
) -> Result<(Expansion, Point), Error> {
    if order > 64 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, at)?;
    polynomial(ctx, &mut b, &source.numerator, 8)?;
    polynomial(ctx, &mut b, &source.denominator, 8)?;
    if source.denominator.is_zero() {
        return Err(Error::InvalidInput);
    }
    let g = b.gcd(&source.numerator, &source.denominator)?;
    let numerator = b.divide_exact(&source.numerator, &g)?;
    let denominator = b.divide_exact(&source.denominator, &g)?;
    if denominator.coefficients()[0] == q(0) {
        return Err(Error::InvalidInput);
    }
    let radius = radius(&mut b, &denominator)?;
    let len = order + 1;
    let mut d = denominator.coefficients().to_vec();
    d.resize(len, q(0));
    let inverse = formal::reciprocal(&mut b, &d)?;
    let coefficients = formal::convolution(&mut b, numerator.coefficients(), &inverse, len)?;
    let t = Poly::new(coefficients.clone());
    let product = b.multiply(&denominator, &t)?;
    let delta = b.subtract(&numerator, &product)?;
    let terms = delta.coefficients();
    require(terms.iter().take(len).all(|x| *x == q(0)))?;
    let residual = Poly::new(terms.get(len..).unwrap_or_default().to_vec());
    ctx.check_polynomial(&residual)?;
    let reduced = Fraction {
        numerator,
        denominator,
    };
    let expansion = Expansion {
        radius,
        coefficients,
        reduced,
        residual,
        original_denominator: source.denominator.clone(),
    };
    let original = b.evaluate(&source.denominator, at)?;
    if original == q(0) {
        return Ok((expansion, Point::SourceExcluded));
    }
    // A strict triangle inequality also certifies points beyond the
    // conservative lower bound. Equality never proves convergence.
    let d = expansion.reduced.denominator.coefficients();
    let x = magnitude(at);
    let mut tail = q(0);
    for c in d[1..].iter().rev() {
        let sum = b.add_scalar(&tail, &magnitude(c))?;
        tail = b.multiply_scalar(&sum, &x)?;
    }
    let margin = b.subtract_scalar(&magnitude(&d[0]), &tail)?;
    if margin.numerator() <= &Integer::zero() {
        return Ok((expansion, Point::OutsideCertifiedDisk));
    }
    let p = b.evaluate(&source.numerator, at)?;
    let value = b.quotient(&p, &original)?;
    let sum = b.evaluate(&t, at)?;
    let remainder = b.subtract_scalar(&value, &sum)?;
    let mut check = b.evaluate(&expansion.residual, at)?;
    for _ in 0..len {
        check = b.multiply_scalar(&check, at)?;
    }
    let divisor = b.evaluate(&expansion.reduced.denominator, at)?;
    require(b.multiply_scalar(&remainder, &divisor)? == check)?;
    Ok((expansion, Point::Inside { sum, remainder }))
}

#[test]
fn complex_boundary_and_removable_holes() {
    let c = EvaluationContext::default();
    let mut f = Fraction {
        numerator: Poly::new(vec![q(1)]),
        denominator: Poly::new(vec![q(1), q(0), q(1)]),
    };
    let (e, p) = expand(&c, &f, 2, &q(1)).unwrap();
    assert_eq!(p, Point::OutsideCertifiedDisk);
    assert_eq!(e.coefficients, [q(1), q(0), -q(1)]);
    let Radius::ExactPower { degree, value } = e.radius else {
        panic!("expected binomial radius");
    };
    assert_eq!((degree, value), (2, q(1)));
    f.denominator = Poly::new(vec![q(1), -q(1)]);
    let x = Rational::new(1.into(), 2.into()).unwrap();
    let (e, p) = expand(&c, &f, 3, &x).unwrap();
    assert_eq!(e.coefficients, vec![q(1); 4]);
    let Point::Inside { sum, remainder } = p else {
        panic!("expected interior point");
    };
    assert_eq!(sum, Rational::new(15.into(), 8.into()).unwrap());
    assert_eq!(remainder, Rational::new(1.into(), 8.into()).unwrap());
    f.numerator = f.denominator.clone();
    let (e, p) = expand(&c, &f, 0, &q(1)).unwrap();
    assert_eq!(e.radius, Radius::Entire);
    assert_eq!(p, Point::SourceExcluded);
    f.denominator = Poly::new(vec![q(0), q(1)]);
    assert_eq!(expand(&c, &f, 2, &q(1)), Err(Error::InvalidInput));
}
