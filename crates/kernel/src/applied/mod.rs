//! Exact equal-period models. Rates are effective per period, with no
//! currency rounding, annualization, day counts or inferred payment dates.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};
use mathema::{Integer, Rational};

pub mod cash;
pub mod life;
pub mod rates;
pub mod states;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Undefined,
    UnsupportedSize,
    InvalidCertificate,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(e: EvaluationError) -> Self {
        Self::Evaluation(e)
    }
}

fn q(n: usize) -> Rational {
    Rational::from(Integer::from(n as u64))
}

fn check(condition: bool) -> Result<(), Error> {
    condition.then_some(()).ok_or(Error::InvalidCertificate)
}

fn nonnegative(x: &Rational) -> Result<(), Error> {
    if x.numerator() < &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn discount(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    rate: &Rational,
) -> Result<Rational, Error> {
    ctx.check_rational(rate)?;
    let growth = b.add_scalar(&q(1), rate)?;
    if growth.numerator() <= &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    Ok(b.quotient(&q(1), &growth)?)
}

#[cfg(test)]
fn frac(n: i32, d: i32) -> Rational {
    Rational::new(n.into(), d.into()).unwrap()
}
