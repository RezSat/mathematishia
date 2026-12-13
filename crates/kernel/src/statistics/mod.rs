//! Exact bounded statistics. Observations are complete, with no implicit
//! deletion or imputation. Statistical models are explicit at the call site.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};
use mathema::{Integer, Rational};

pub mod agreement;
pub mod conjugate;
pub mod continuous;
pub mod counts;
pub mod finite;
pub mod inference;
pub mod moments;
pub mod negative_binomial;
pub mod normal;
pub mod ranks;
pub mod survival;
pub mod weighted;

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

// Stable merge sort with fallible, metered rational comparisons.
fn sorted(b: &mut WorkBudget, values: &[Rational]) -> Result<Vec<usize>, Error> {
    let n = values.len();
    let mut order: Vec<_> = (0..n).collect();
    let mut temp = vec![0; n];
    let mut width = 1;
    while width < n {
        b.charge(n as u64)?;
        for start in (0..n).step_by(2 * width) {
            let mid = (start + width).min(n);
            let end = (mid + width).min(n);
            let (mut i, mut j) = (start, mid);
            for slot in &mut temp[start..end] {
                if j == end || (i < mid && le(b, &values[order[i]], &values[order[j]])?) {
                    *slot = order[i];
                    i += 1;
                } else {
                    *slot = order[j];
                    j += 1;
                }
            }
        }
        std::mem::swap(&mut order, &mut temp);
        width *= 2;
    }
    Ok(order)
}
