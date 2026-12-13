//! Finite Fourier series of period 2 pi, with real coefficients.
use super::*;
use crate::RationalPolynomial as Poly;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trigonometric {
    /// The series starts with a0/2. Pair zero multiplies cos(x), sin(x).
    pub a0: Rational,
    pub harmonics: Vec<(Rational, Rational)>,
}

impl Trigonometric {
    fn laurent(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<Vec<Complex>, Error> {
        let n = self.harmonics.len();
        if n > 32 {
            return Err(Error::UnsupportedSize);
        }
        let two = z(2, 0).re;
        ctx.check_rational(&self.a0)?;
        let mut c = vec![z(0, 0); 2 * n + 1];
        c[n].re = b.quotient(&self.a0, &two)?;
        for (j, (a, d)) in self.harmonics.iter().enumerate() {
            ctx.check_rational(a)?;
            ctx.check_rational(d)?;
            let re = b.quotient(a, &two)?;
            let im = b.quotient(d, &two)?;
            c[n + j + 1] = Complex {
                re: re.clone(),
                im: -&im,
            };
            c[n - j - 1] = Complex { re, im };
        }
        Ok(c)
    }

    /// Increasing frequency order, from -n through +n.
    pub fn coefficients(&self, ctx: &EvaluationContext) -> Result<Vec<Complex>, Error> {
        self.laurent(ctx, &mut WorkBudget::new(ctx.limits()))
    }

    /// Linear Laurent convolution, without circular aliasing.
    pub fn product(&self, ctx: &EvaluationContext, other: &Self) -> Result<Self, Error> {
        let n = self.harmonics.len().saturating_add(other.harmonics.len());
        if n > 32 {
            return Err(Error::UnsupportedSize);
        }
        let mut b = WorkBudget::new(ctx.limits());
        let left = self.laurent(ctx, &mut b)?;
        let right = other.laurent(ctx, &mut b)?;
        let mut c = vec![z(0, 0); 2 * n + 1];
        for (i, x) in left.iter().enumerate() {
            for (j, y) in right.iter().enumerate() {
                let term = x.product(&mut b, y)?;
                c[i + j] = c[i + j].sum(&mut b, &term)?;
            }
        }
        let a0 = b.add_scalar(&c[n].re, &c[n].re)?;
        let mut harmonics = Vec::new();
        for k in 1..=n {
            let (pos, neg) = (&c[n + k], &c[n - k]);
            let cosine = b.add_scalar(&pos.re, &neg.re)?;
            let sine = b.subtract_scalar(&neg.im, &pos.im)?;
            harmonics.push((cosine, sine));
        }
        let result = Self { a0, harmonics };
        require(result.laurent(ctx, &mut b)? == c)?;
        Ok(result)
    }
}

/// Harmonic k is represented by a_k - i b_k. Entry j multiplies
/// pi^(-j-1). The constant is a0 (twice the mean).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piecewise {
    pub a0: Rational,
    pub harmonics: Vec<Vec<Complex>>,
}

// exp(-i k pi u) for u = index/2, index in -2..=2.
fn phase(index: i32, k: i32) -> Complex {
    match (index * k).rem_euclid(4) {
        0 => z(1, 0),
        1 => z(0, -1),
        2 => z(-1, 0),
        _ => z(0, 1),
    }
}

/// Four consecutive half-unit intervals in u=x/pi covering [-1,1].
/// Polynomials are in u, ascending powers. Endpoints have measure zero.
pub fn pieces(
    ctx: &EvaluationContext,
    polynomials: &[Poly; 4],
    count: usize,
) -> Result<Piecewise, Error> {
    if count > 32 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut a0 = z(0, 0).re;
    let mut harmonics = vec![vec![z(0, 0); 5]; count];
    for (i, polynomial) in polynomials.iter().enumerate() {
        if polynomial.coefficients().len() > 5 {
            return Err(Error::UnsupportedSize);
        }
        ctx.check_polynomial(polynomial)?;
        let index = i as i32 - 2;
        let lo = b.quotient(&z(index, 0).re, &z(2, 0).re)?;
        let hi = b.quotient(&z(index + 1, 0).re, &z(2, 0).re)?;
        let mut lower = z(1, 0).re;
        let mut upper = lower.clone();
        for (j, coefficient) in polynomial.coefficients().iter().enumerate() {
            lower = b.multiply_scalar(&lower, &lo)?;
            upper = b.multiply_scalar(&upper, &hi)?;
            let delta = b.subtract_scalar(&upper, &lower)?;
            let term = b.multiply_scalar(&delta, coefficient)?;
            let area = b.quotient(&term, &z(j as i32 + 1, 0).re)?;
            a0 = b.add_scalar(&a0, &area)?;
        }
        let mut derivative = polynomial.clone();
        for j in 0..5 {
            if derivative.is_zero() {
                break;
            }
            let left = b.evaluate(&derivative, &lo)?;
            let right = b.evaluate(&derivative, &hi)?;
            for (h, coefficients) in harmonics.iter_mut().enumerate() {
                let k = h as i32 + 1;
                let mut l = phase(index, k);
                let mut r = phase(index + 1, k);
                for _ in 0..=j {
                    l = l.product(&mut b, &z(0, -1))?;
                    r = r.product(&mut b, &z(0, -1))?;
                }
                // Repeated integration by parts gives (left-right)
                // multiplied by (-i/k)^(j+1) at derivative order j.
                let divisor = z(k.pow(j as u32 + 1), 0).re;
                let mut scale = |x: &Rational, wave: &Complex| -> Result<Complex, Error> {
                    let value = b.quotient(x, &divisor)?;
                    Complex {
                        re: value,
                        im: z(0, 0).re,
                    }
                    .product(&mut b, wave)
                };
                let start = scale(&left, &l)?;
                let end = scale(&-&right, &r)?;
                let term = start.sum(&mut b, &end)?;
                coefficients[j] = coefficients[j].sum(&mut b, &term)?;
            }
            derivative = b.differentiate(&derivative)?;
        }
    }
    Ok(Piecewise { a0, harmonics })
}

#[test]
fn square_wave_and_cosine_product() {
    let ctx = EvaluationContext::default();
    let one = z(1, 0).re;
    let cosine = Trigonometric {
        a0: z(0, 0).re,
        harmonics: vec![(one.clone(), z(0, 0).re)],
    };
    let square = cosine.product(&ctx, &cosine).unwrap();
    assert_eq!(square.a0, one);
    let half = Rational::new(1.into(), 2.into()).unwrap();
    assert_eq!(square.harmonics[1].0, half);
    let p = |x| Poly::new(vec![z(x, 0).re]);
    let wave = pieces(&ctx, &[p(-1), p(-1), p(1), p(1)], 2).unwrap();
    assert_eq!(wave.a0, z(0, 0).re);
    assert_eq!(wave.harmonics[0][0], z(0, -4));
    assert_eq!(wave.harmonics[1][0], z(0, 0));
}
