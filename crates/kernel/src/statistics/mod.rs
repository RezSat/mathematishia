//! Exact bounded statistics. Observations are complete, with no implicit
//! deletion or imputation. Statistical models are explicit at the call site.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};
use mathema::{Integer, Rational};

pub mod counts;
pub mod moments;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    UnsupportedSize,
    InvalidCertificate,
    Undefined,
    RankDeficient,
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

fn square(b: &mut WorkBudget, x: &Rational) -> Result<Rational, Error> {
    Ok(b.multiply_scalar(x, x)?)
}

fn admit(ctx: &EvaluationContext, b: &mut WorkBudget, x: &Rational) -> Result<(), Error> {
    ctx.check_rational(x)?;
    b.add_scalar(&q(0), x)?;
    Ok(())
}

fn probability(ctx: &EvaluationContext, b: &mut WorkBudget, x: &Rational) -> Result<(), Error> {
    admit(ctx, b, x)?;
    if x.numerator() < &Integer::zero() || x.numerator() > x.denominator() {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn le(b: &mut WorkBudget, x: &Rational, y: &Rational) -> Result<bool, Error> {
    Ok(b.subtract_scalar(x, y)?.numerator() <= &Integer::zero())
}

#[cfg(test)]
fn frac(n: i32, d: i32) -> Rational {
    Rational::new(n.into(), d.into()).unwrap()
}
