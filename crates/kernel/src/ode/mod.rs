//! Exact discrete and formal differential equation models. A zero discrete
//! residual does not imply a zero error relative to the continuum solution.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, RationalPolynomial as Poly};
use mathema::{Integer, Rational};

pub mod boundary;
pub mod poisson;
pub mod stepping;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    UnsupportedSize,
    InvalidCertificate,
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

fn q(n: usize) -> Rational {
    Rational::from(Integer::from(n as u64))
}

fn positive(x: &Rational) -> Result<(), Error> {
    if x.numerator() <= &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn primitive(b: &mut WorkBudget, p: &Poly) -> Result<Poly, Error> {
    let mut c = vec![q(0)];
    for (i, x) in p.coefficients().iter().enumerate() {
        c.push(b.quotient(x, &q(i + 1))?);
    }
    let result = Poly::new(c);
    require(b.differentiate(&result)? == *p)?;
    Ok(result)
}

#[cfg(test)]
fn f(n: i32, d: i32) -> Rational {
    Rational::new(n.into(), d.into()).unwrap()
}
