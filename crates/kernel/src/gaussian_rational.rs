//! Q(i) with one cumulative budget per public operation. The rational
//! coordinates avoid creating a separate field context at each product.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};
use mathema::{Integer, Rational};

pub mod fourier;
pub mod residues;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Undefined,
    UnsupportedSize,
    InvalidCertificate,
    BoundaryPole,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Complex {
    pub re: Rational,
    pub im: Rational,
}

fn z(re: i32, im: i32) -> Complex {
    Complex {
        re: Rational::from(Integer::from(re)),
        im: Rational::from(Integer::from(im)),
    }
}

impl Complex {
    fn admit(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        for x in [&self.re, &self.im] {
            ctx.check_rational(x)?;
            b.add_scalar(&z(0, 0).re, x)?;
        }
        Ok(())
    }

    fn sum(&self, b: &mut WorkBudget, y: &Self) -> Result<Self, Error> {
        Ok(Self {
            re: b.add_scalar(&self.re, &y.re)?,
            im: b.add_scalar(&self.im, &y.im)?,
        })
    }

    fn product(&self, b: &mut WorkBudget, y: &Self) -> Result<Self, Error> {
        let ac = b.multiply_scalar(&self.re, &y.re)?;
        let bd = b.multiply_scalar(&self.im, &y.im)?;
        let ad = b.multiply_scalar(&self.re, &y.im)?;
        let bc = b.multiply_scalar(&self.im, &y.re)?;
        let result = Self {
            re: b.subtract_scalar(&ac, &bd)?,
            im: b.add_scalar(&ad, &bc)?,
        };
        // Independent three-product identity for the cross term.
        let x_sum = b.add_scalar(&self.re, &self.im)?;
        let y_sum = b.add_scalar(&y.re, &y.im)?;
        let all = b.multiply_scalar(&x_sum, &y_sum)?;
        let cross = b.subtract_scalar(&all, &ac)?;
        require(b.subtract_scalar(&cross, &bd)? == result.im)?;
        Ok(result)
    }

    fn norm(&self, b: &mut WorkBudget) -> Result<Rational, Error> {
        let a = b.multiply_scalar(&self.re, &self.re)?;
        let d = b.multiply_scalar(&self.im, &self.im)?;
        Ok(b.add_scalar(&a, &d)?)
    }

    fn reciprocal(&self, b: &mut WorkBudget) -> Result<Self, Error> {
        let norm = self.norm(b)?;
        if norm.numerator().is_zero() {
            return Err(Error::Undefined);
        }
        let result = Self {
            re: b.quotient(&self.re, &norm)?,
            im: b.quotient(&(-&self.im), &norm)?,
        };
        require(self.product(b, &result)? == z(1, 0))?;
        Ok(result)
    }

    fn prepare(&self, ctx: &EvaluationContext) -> Result<WorkBudget, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.admit(ctx, &mut b)?;
        Ok(b)
    }

    pub fn add(&self, ctx: &EvaluationContext, y: &Self) -> Result<Self, Error> {
        let mut b = self.prepare(ctx)?;
        y.admit(ctx, &mut b)?;
        self.sum(&mut b, y)
    }

    pub fn multiply(&self, ctx: &EvaluationContext, y: &Self) -> Result<Self, Error> {
        let mut b = self.prepare(ctx)?;
        y.admit(ctx, &mut b)?;
        self.product(&mut b, y)
    }

    pub fn conjugate(&self, ctx: &EvaluationContext) -> Result<Self, Error> {
        self.prepare(ctx)?;
        Ok(Self {
            re: self.re.clone(),
            im: -&self.im,
        })
    }

    /// Absolute value is the nonnegative square root of the returned norm.
    pub fn squared_abs(&self, ctx: &EvaluationContext) -> Result<Rational, Error> {
        self.norm(&mut self.prepare(ctx)?)
    }

    pub fn inverse(&self, ctx: &EvaluationContext) -> Result<Self, Error> {
        self.reciprocal(&mut self.prepare(ctx)?)
    }

    /// Reject zero to a nonpositive power, including 0^0.
    pub fn power(&self, ctx: &EvaluationContext, exponent: &Integer) -> Result<Self, Error> {
        let mut b = self.prepare(ctx)?;
        let bits = exponent.bit_len();
        if bits > 256
            || bits
                > ctx
                    .limits()
                    .max_scalar_bits
                    .min(ctx.limits().max_intermediate_scalar_bits)
        {
            return Err(Error::UnsupportedSize);
        }
        if *self == z(0, 0) && exponent <= &Integer::zero() {
            return Err(Error::Undefined);
        }
        let negative = exponent < &Integer::zero();
        let mut x = if negative {
            self.reciprocal(&mut b)?
        } else {
            self.clone()
        };
        let mut n = if negative {
            -exponent
        } else {
            exponent.clone()
        };
        let mut result = z(1, 0);
        while !n.is_zero() {
            b.charge(1)?;
            let (next, bit) = n
                .div_rem_euclidean(&Integer::from(2))
                .ok_or(Error::InvalidInput)?;
            if bit.is_one() {
                result = result.product(&mut b, &x)?;
            }
            n = next;
            if !n.is_zero() {
                x = x.product(&mut b, &x)?;
            }
        }
        Ok(result)
    }

    /// Ascending coefficients, degree at most 32.
    pub fn evaluate(&self, ctx: &EvaluationContext, coefficients: &[Self]) -> Result<Self, Error> {
        let mut b = self.prepare(ctx)?;
        polynomial(ctx, &mut b, coefficients)?;
        let mut result = z(0, 0);
        for c in coefficients.iter().rev() {
            result = result.product(&mut b, self)?.sum(&mut b, c)?;
        }
        Ok(result)
    }
}

fn polynomial(ctx: &EvaluationContext, b: &mut WorkBudget, p: &[Complex]) -> Result<(), Error> {
    if p.is_empty() {
        return Err(Error::InvalidInput);
    }
    if p.len() > 33 {
        return Err(Error::UnsupportedSize);
    }
    for c in p {
        c.admit(ctx, b)?;
    }
    Ok(())
}

#[test]
fn exact_i() {
    let c = EvaluationContext::default();
    let x = z(1, 1);
    assert_eq!(x.multiply(&c, &z(1, -1)), Ok(z(2, 0)));
    let i = z(0, 1);
    assert_eq!(i.power(&c, &(-1).into()), Ok(z(0, -1)));
    assert_eq!(i.power(&c, &2.into()), Ok(z(-1, 0)));
    let poly = [z(1, 0), z(0, 0), z(1, 0)];
    assert_eq!(i.evaluate(&c, &poly), Ok(z(0, 0)));
    assert_eq!(z(0, 0).inverse(&c), Err(Error::Undefined));
    assert_eq!(z(3, 4).squared_abs(&c), Ok(z(25, 0).re));
}
