//! Exact causal recurrences in the lag variable. No implicit fitting,
//! circular convolution, floating tolerances or inferred sample frequency.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, RationalPolynomial};
use mathema::{Integer, Rational};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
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

fn admit(ctx: &EvaluationContext, b: &mut WorkBudget, xs: &[Rational]) -> Result<(), Error> {
    b.charge(xs.len() as u64)?;
    for x in xs {
        ctx.check_rational(x)?;
    }
    Ok(())
}

// Schur reduction of z^p A(1/z), represented in descending order.
// Strict interior requires |last| < |first| by the product of roots.
// Under this condition subtracting (last/first) times the reversal
// preserves the interior count by Rouche and removes one zero at zero.
// On the circle a zero of either polynomial forces a zero of both,
// so boundary roots cannot become strict successes at a later step.
fn stable(b: &mut WorkBudget, coefficients: &[Rational]) -> Result<bool, Error> {
    let mut a = coefficients.to_vec();
    while a.len() > 1 {
        let n = a.len() - 1;
        let reflection = b.quotient(&a[n], &a[0])?;
        let square = b.multiply_scalar(&reflection, &reflection)?;
        if square.numerator() >= square.denominator() {
            return Ok(false);
        }
        let mut next = Vec::with_capacity(n);
        for j in 0..n {
            let reflected = b.multiply_scalar(&reflection, &a[n - j])?;
            next.push(b.subtract_scalar(&a[j], &reflected)?);
        }
        a = next;
    }
    Ok(true)
}

fn lag_sum(
    b: &mut WorkBudget,
    weights: &[Rational],
    history: &[Rational],
) -> Result<Rational, Error> {
    let mut sum = q(0);
    for (w, x) in weights.iter().zip(history.iter().rev()) {
        let term = b.multiply_scalar(w, x)?;
        sum = b.add_scalar(&sum, &term)?;
    }
    Ok(sum)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub output: Vec<Rational>,
    pub recurrence_stable: bool,
    pub bibo_stable: bool,
    pub reduced_denominator: RationalPolynomial,
}

/// A(L)y = B(L)x, ascending lag coefficients including A[0]=1.
/// Zero prehistory. Returns exactly input.len() samples. Append zeros
/// to the input to observe the tail. A unit pulse yields the impulse response.
pub fn filter(
    ctx: &EvaluationContext,
    numerator: &[Rational],
    denominator: &[Rational],
    input: &[Rational],
) -> Result<Response, Error> {
    if input.len() > 4096 || numerator.len() > 17 || denominator.len() > 17 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for values in [numerator, denominator, input] {
        admit(ctx, &mut b, values)?;
    }
    if numerator.is_empty() || denominator.first() != Some(&q(1)) {
        return Err(Error::InvalidInput);
    }
    let a = RationalPolynomial::new(denominator.to_vec());
    let p = RationalPolynomial::new(numerator.to_vec());
    let common = b.gcd(&a, &p)?;
    let reduced_denominator = b.divide_exact(&a, &common)?;
    let reduced_numerator = b.divide_exact(&p, &common)?;
    let recurrence_stable = stable(&mut b, a.coefficients())?;
    let d = reduced_denominator.coefficients();
    let bibo_stable = stable(&mut b, d)?;
    let mut output = Vec::with_capacity(input.len());
    for i in 0..input.len() {
        let rhs = lag_sum(&mut b, numerator, &input[..=i])?;
        let past = lag_sum(&mut b, &denominator[1..], &output)?;
        output.push(b.subtract_scalar(&rhs, &past)?);
        let lhs = lag_sum(&mut b, d, &output)?;
        let check = lag_sum(&mut b, reduced_numerator.coefficients(), &input[..=i])?;
        if lhs != check {
            return Err(Error::InvalidCertificate);
        }
    }
    Ok(Response {
        output,
        recurrence_stable,
        bibo_stable,
        reduced_denominator,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forecast {
    pub means: Vec<Rational>,
    pub error_variances: Vec<Rational>,
    pub impulse: Vec<Rational>,
    pub causal_stationary: bool,
}

/// Supplied AR coefficients ordered lag one first, history oldest first.
/// Innovations are independent, zero mean with the supplied common variance.
/// Finite forecasts remain defined even when the stationarity test fails.
pub fn forecast(
    ctx: &EvaluationContext,
    history: &[Rational],
    coefficients: &[Rational],
    intercept: &Rational,
    variance: &Rational,
    horizon: usize,
) -> Result<Forecast, Error> {
    if history.len() > 4096 || coefficients.len() > 8 || horizon > 128 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, history)?;
    admit(ctx, &mut b, coefficients)?;
    ctx.check_rational(intercept)?;
    ctx.check_rational(variance)?;
    if history.len() < coefficients.len() || variance.numerator() < &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    let mut a = vec![q(1)];
    for c in coefficients {
        a.push(b.subtract_scalar(&q(0), c)?);
    }
    let causal_stationary = stable(&mut b, &a)?;
    let mut values = history[history.len() - coefficients.len()..].to_vec();
    let mut impulse = Vec::new();
    let mut error_variances = Vec::new();
    let mut cumulative = q(0);
    for j in 0..horizon {
        let prediction = lag_sum(&mut b, coefficients, &values)?;
        values.push(b.add_scalar(intercept, &prediction)?);
        let response = if j == 0 {
            q(1)
        } else {
            lag_sum(&mut b, coefficients, &impulse)?
        };
        let square = b.multiply_scalar(&response, &response)?;
        cumulative = b.add_scalar(&cumulative, &square)?;
        error_variances.push(b.multiply_scalar(variance, &cumulative)?);
        impulse.push(response);
    }
    Ok(Forecast {
        means: values.split_off(coefficients.len()),
        error_variances,
        impulse,
        causal_stationary,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Serial {
    pub mean: Rational,
    pub autocovariance: Vec<Rational>,
    pub autocorrelation: Option<Vec<Rational>>,
}

/// Equally spaced sample. All lag sums use the full sample size divisor.
pub fn serial(ctx: &EvaluationContext, data: &[Rational], max_lag: usize) -> Result<Serial, Error> {
    if data.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    if max_lag >= data.len() {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, data)?;
    let n = q(data.len());
    let mut sum = q(0);
    for x in data {
        sum = b.add_scalar(&sum, x)?;
    }
    let mean = b.quotient(&sum, &n)?;
    let mut centered = Vec::new();
    for x in data {
        centered.push(b.subtract_scalar(x, &mean)?);
    }
    let mut autocovariance = Vec::new();
    for lag in 0..=max_lag {
        let mut total = q(0);
        for (x, y) in centered.iter().zip(&centered[lag..]) {
            let product = b.multiply_scalar(x, y)?;
            total = b.add_scalar(&total, &product)?;
        }
        autocovariance.push(b.quotient(&total, &n)?);
    }
    let autocorrelation = if autocovariance[0] == q(0) {
        None
    } else {
        let mut rho = Vec::new();
        for value in &autocovariance {
            rho.push(b.quotient(value, &autocovariance[0])?);
        }
        Some(rho)
    };
    Ok(Serial {
        mean,
        autocovariance,
        autocorrelation,
    })
}

#[test]
fn stability_boundary_and_cancellation() {
    let ctx = EvaluationContext::default();
    let pulse = [q(1), q(0), q(0)];
    let unit = [q(1), -q(1)];
    let hidden = filter(&ctx, &unit, &unit, &pulse).unwrap();
    assert_eq!(hidden.output, pulse);
    assert!(!hidden.recurrence_stable && hidden.bibo_stable);
    let boundary = filter(&ctx, &[q(1)], &[q(1), q(0), q(1)], &pulse).unwrap();
    assert!(!boundary.bibo_stable);
    let half = Rational::new(1.into(), 2.into()).unwrap();
    let a = [q(1), -half.clone()];
    let response = filter(&ctx, &[q(1)], &a, &pulse).unwrap();
    let phi = [half.clone()];
    let fit = forecast(&ctx, &[q(4)], &phi, &q(0), &q(1), 3).unwrap();
    assert!(fit.causal_stationary && response.bibo_stable);
    assert_eq!(response.output, fit.impulse);
    assert_eq!(fit.means, [q(2), q(1), half]);
    let expected = Rational::new(5.into(), 4.into()).unwrap();
    assert_eq!(fit.error_variances[1], expected);
    let flat = serial(&ctx, &[q(1), q(1)], 1).unwrap();
    assert_eq!(flat.autocorrelation, None);
}
