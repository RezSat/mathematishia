//! Half-integer gamma factors and classical polynomial weights.
//! Pi and its square root remain symbolic throughout.
use super::*;

/// coefficient times sqrt(pi) raised to the indicated signed power.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scaled {
    pub coefficient: Rational,
    pub sqrt_pi_power: i8,
}

fn positive_gamma(b: &mut WorkBudget, twice: usize) -> Result<Scaled, Error> {
    let odd = twice % 2;
    let mut coefficient = q(1);
    for j in ((2 - odd)..twice).step_by(2) {
        let factor = b.quotient(&q(j), &q(2))?;
        coefficient = b.multiply_scalar(&coefficient, &factor)?;
    }
    Ok(Scaled {
        coefficient,
        sqrt_pi_power: odd as i8,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gamma {
    /// None denotes a simple pole, with an exact reciprocal zero.
    pub value: Option<Scaled>,
    pub reciprocal: Scaled,
}

/// Evaluate at twice_argument / 2, including negative half-integers.
pub fn gamma(ctx: &EvaluationContext, twice_argument: i32) -> Result<Gamma, Error> {
    if !(-64..=129).contains(&twice_argument) {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, &q(1))?;
    let value = if twice_argument > 0 {
        positive_gamma(&mut b, twice_argument as usize)?
    } else if twice_argument % 2 == 0 {
        return Ok(Gamma {
            value: None,
            reciprocal: Scaled {
                coefficient: q(0),
                sqrt_pi_power: 0,
            },
        });
    } else {
        let mut coefficient = q(1);
        let mut check = q(1);
        for j in (twice_argument..0).step_by(2) {
            let factor = b.quotient(&-q(j.unsigned_abs() as usize), &q(2))?;
            coefficient = b.quotient(&coefficient, &factor)?;
            check = b.multiply_scalar(&check, &factor)?;
        }
        require(b.multiply_scalar(&coefficient, &check)? == q(1))?;
        Scaled {
            coefficient,
            sqrt_pi_power: 1,
        }
    };
    let reciprocal = Scaled {
        coefficient: b.quotient(&q(1), &value.coefficient)?,
        sqrt_pi_power: -value.sqrt_pi_power,
    };
    Ok(Gamma {
        value: Some(value),
        reciprocal,
    })
}

/// B(a/2, d/2) for positive integer arguments a and d.
pub fn beta(ctx: &EvaluationContext, a: usize, d: usize) -> Result<Scaled, Error> {
    if a == 0 || d == 0 {
        return Err(Error::InvalidInput);
    }
    if a > 129 || d > 129 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let x = positive_gamma(&mut b, a)?;
    let y = positive_gamma(&mut b, d)?;
    let z = positive_gamma(&mut b, a + d)?;
    let product = b.multiply_scalar(&x.coefficient, &y.coefficient)?;
    let coefficient = b.quotient(&product, &z.coefficient)?;
    let sqrt_pi_power = x.sqrt_pi_power + y.sqrt_pi_power - z.sqrt_pi_power;
    require(b.multiply_scalar(&coefficient, &z.coefficient)? == product)?;
    Ok(Scaled {
        coefficient,
        sqrt_pi_power,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Legendre,
    ChebyshevFirst,
    HermitePhysicists,
    Laguerre,
}

impl Family {
    // Weight moments with the common sqrt(pi) power factored out.
    fn moment(self, b: &mut WorkBudget, i: usize) -> Result<Rational, Error> {
        if self == Self::Laguerre {
            return Ok(positive_gamma(b, 2 * (i + 1))?.coefficient);
        }
        if !i.is_multiple_of(2) {
            return Ok(q(0));
        }
        match self {
            Self::Legendre => Ok(b.quotient(&q(2), &q(i + 1))?),
            Self::HermitePhysicists => Ok(positive_gamma(b, i + 1)?.coefficient),
            Self::ChebyshevFirst => {
                let top = positive_gamma(b, i + 1)?;
                let bottom = positive_gamma(b, i + 2)?;
                Ok(b.quotient(&top.coefficient, &bottom.coefficient)?)
            }
            Self::Laguerre => Err(Error::InvalidCertificate),
        }
    }

    // (constant + linear*x) P_j - back P_(j-1), all divided by divisor.
    fn recurrence(self, j: usize) -> (Rational, Rational, Rational, usize) {
        match self {
            Self::Legendre => (q(0), q(2 * j + 1), q(j), j + 1),
            Self::ChebyshevFirst if j == 0 => (q(0), q(1), q(0), 1),
            Self::ChebyshevFirst => (q(0), q(2), q(1), 1),
            Self::HermitePhysicists => (q(0), q(2), q(2 * j), 1),
            Self::Laguerre => (q(2 * j + 1), -q(1), q(j), j + 1),
        }
    }

    /// Return P_n and its exact squared norm. Check orthogonality against
    /// every lower monomial, which spans the lower-degree polynomials.
    pub fn polynomial(self, ctx: &EvaluationContext, n: usize) -> Result<(Poly, Scaled), Error> {
        if n > 32 || n > ctx.limits().max_polynomial_degree {
            return Err(Error::UnsupportedSize);
        }
        let mut b = WorkBudget::new(ctx.limits());
        let mut previous = Poly::zero();
        let mut current = Poly::new(vec![q(1)]);
        polynomial(ctx, &mut b, &current, 32)?;
        for j in 0..n {
            let (constant, linear, back, divisor) = self.recurrence(j);
            let front = b.multiply(&current, &Poly::new(vec![constant, linear]))?;
            let tail = b.multiply(&previous, &Poly::new(vec![back]))?;
            let numerator = b.subtract(&front, &tail)?;
            previous = current;
            current = b.divide_exact(&numerator, &Poly::new(vec![q(divisor)]))?;
        }
        require(current.degree() == Some(n))?;
        let mut moments = Vec::new();
        for i in 0..=2 * n {
            moments.push(self.moment(&mut b, i)?);
        }
        let mut norm = q(0);
        for i in 0..=n {
            let mut integral = q(0);
            for (x, moment) in current.coefficients().iter().zip(&moments[i..]) {
                let term = b.multiply_scalar(x, moment)?;
                integral = b.add_scalar(&integral, &term)?;
            }
            if i < n {
                require(integral == q(0))?;
            }
            let term = b.multiply_scalar(&integral, &current.coefficients()[i])?;
            norm = b.add_scalar(&norm, &term)?;
        }
        require(norm.numerator() > &Integer::zero())?;
        let sqrt_pi_power = match self {
            Self::ChebyshevFirst => 2,
            Self::HermitePhysicists => 1,
            _ => 0,
        };
        let squared = Scaled {
            coefficient: norm,
            sqrt_pi_power,
        };
        Ok((current, squared))
    }
}

#[test]
fn symbolic_constants_and_weight_conventions() {
    let ctx = EvaluationContext::default();
    let g = gamma(&ctx, -1).unwrap().value.unwrap();
    assert_eq!((g.coefficient, g.sqrt_pi_power), (-q(2), 1));
    assert_eq!(gamma(&ctx, -4).unwrap().reciprocal.coefficient, q(0));
    assert_eq!(beta(&ctx, 1, 1).unwrap().sqrt_pi_power, 2);
    assert_eq!(beta(&ctx, 1, 2).unwrap().coefficient, q(2));
    let (t, _) = Family::ChebyshevFirst.polynomial(&ctx, 3).unwrap();
    assert_eq!(t.coefficients(), &[q(0), -q(3), q(0), q(4)]);
    let (h, norm) = Family::HermitePhysicists.polynomial(&ctx, 2).unwrap();
    assert_eq!(h.coefficients(), &[-q(2), q(0), q(4)]);
    assert_eq!(norm.coefficient, q(8));
    let (_, norm) = Family::Legendre.polynomial(&ctx, 2).unwrap();
    assert_eq!(norm.coefficient, Rational::new(2.into(), 5.into()).unwrap());
    let (_, norm) = Family::Laguerre.polynomial(&ctx, 3).unwrap();
    assert_eq!(norm.coefficient, q(1));
}
