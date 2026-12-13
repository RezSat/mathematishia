//! Unilateral Laplace transforms of ordinary causal functions.
//! No impulses or bilateral inverses. Rates and coefficients are exact.
use crate::budget::WorkBudget;
use crate::linear_certificates::{Error, solve_rows};
use crate::{EvaluationContext, LinearSystemSolution, RationalFunction, RationalPolynomial as Poly};
use mathema::{Integer, Rational};

fn q(n: usize) -> Rational {
    Rational::from(Integer::from(n as u64))
}

fn constant(x: Rational) -> Poly {
    Poly::new(vec![x])
}

fn shift(rate: &Rational) -> Poly {
    Poly::new(vec![-rate, q(1)])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    pub polynomial: Poly,
    pub rate: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transform {
    pub function: RationalFunction,
    /// Re(s) must strictly exceed this rate. None means the entire plane.
    pub abscissa: Option<Rational>,
}

fn admit(ctx: &EvaluationContext, signal: &Signal, cap: usize) -> Result<(), Error> {
    if signal.polynomial.degree().is_some_and(|n| n > cap) {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_polynomial(&signal.polynomial)?;
    ctx.check_rational(&signal.rate)?;
    Ok(())
}

// Common denominator (s-a)^(degree+1). Each ascending time coefficient
// contributes k! times that coefficient in descending shifted powers.
fn fraction(b: &mut WorkBudget, signal: &Signal) -> Result<(Poly, Poly), Error> {
    let factor = shift(&signal.rate);
    let mut numerator = Poly::zero();
    let mut denominator = constant(q(1));
    let mut factorial = q(1);
    for (k, x) in signal.polynomial.coefficients().iter().enumerate() {
        if k > 0 {
            factorial = b.multiply_scalar(&factorial, &q(k))?;
        }
        let term = b.multiply_scalar(&factorial, x)?;
        let shifted = b.multiply(&numerator, &factor)?;
        numerator = b.add(&shifted, &constant(term))?;
        denominator = b.multiply(&denominator, &factor)?;
    }
    Ok((numerator, denominator))
}

pub fn laplace(ctx: &EvaluationContext, signal: &Signal) -> Result<Transform, Error> {
    admit(ctx, signal, 16)?;
    let mut b = WorkBudget::new(ctx.limits());
    let (num, den) = fraction(&mut b, signal)?;
    let function = b.rational_function(&num, &den)?;
    let abscissa = (!num.is_zero()).then(|| signal.rate.clone());
    Ok(Transform {
        function,
        abscissa,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Cosine,
}

/// t^n exp(a t) times sine or cosine of frequency w. Integrability on
/// Re(s)>a permits n differentiations with respect to s under the integral.
pub fn oscillatory(
    ctx: &EvaluationContext,
    a: &Rational,
    w: &Rational,
    wave: Wave,
    n: usize,
) -> Result<Transform, Error> {
    if n > 8 {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_rational(a)?;
    ctx.check_rational(w)?;
    let mut b = WorkBudget::new(ctx.limits());
    if *w == q(0) && wave == Wave::Sine {
        return Ok(Transform {
            function: b.rational_function(&Poly::zero(), &constant(q(1)))?,
            abscissa: None,
        });
    }
    let linear = shift(a);
    let square = b.multiply(&linear, &linear)?;
    let frequency = b.multiply_scalar(w, w)?;
    let denominator = b.add(&square, &constant(frequency))?;
    let numerator = match wave {
        Wave::Sine => constant(w.clone()),
        Wave::Cosine => linear,
    };
    let mut function = b.rational_function(&numerator, &denominator)?;
    for _ in 0..n {
        let derivative = b.differentiate_rational(&function)?;
        let negated = b.subtract(&Poly::zero(), derivative.numerator())?;
        function = b.rational_function(&negated, derivative.denominator())?;
    }
    Ok(Transform {
        function,
        abscissa: Some(a.clone()),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inverse {
    /// Sum of these signals on t >= 0. The empty sum is zero.
    pub signals: Vec<Signal>,
    pub abscissa: Option<Rational>,
}

/// The supplied distinct rates and orders must factor the entire monic
/// denominator. Cancellation is allowed. The ROC uses only surviving terms.
pub fn inverse(
    ctx: &EvaluationContext,
    numerator: &Poly,
    denominator: &Poly,
    poles: &[(Rational, usize)],
) -> Result<Inverse, Error> {
    if poles.len() > 16 || poles.iter().any(|(_, k)| *k > 8) {
        return Err(Error::UnsupportedSize);
    }
    if numerator.coefficients().len() > 16 || denominator.coefficients().len() > 17 {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_polynomial(numerator)?;
    ctx.check_polynomial(denominator)?;
    for (a, _) in poles {
        ctx.check_rational(a)?;
    }
    let mut b = WorkBudget::new(ctx.limits());
    decompose(&mut b, numerator, denominator, poles)
}

fn decompose(
    b: &mut WorkBudget,
    numerator: &Poly,
    denominator: &Poly,
    poles: &[(Rational, usize)],
) -> Result<Inverse, Error> {
    let n = poles.iter().map(|(_, k)| k).sum::<usize>();
    if n > 16 {
        return Err(Error::UnsupportedSize);
    }
    if denominator.degree() != Some(n) || numerator.coefficients().len() > n {
        return Err(Error::InvalidInput);
    }
    let mut product = constant(q(1));
    for (i, (rate, order)) in poles.iter().enumerate() {
        if *order == 0 || poles[..i].iter().any(|(a, _)| a == rate) {
            return Err(Error::InvalidInput);
        }
        for _ in 0..*order {
            product = b.multiply(&product, &shift(rate))?;
        }
    }
    if product != *denominator {
        return Err(Error::InvalidInput);
    }
    let mut signals = Vec::new();
    let mut abscissa = None;
    if !numerator.is_zero() {
        // Columns are transforms of t^k exp(a t), cleared by the supplied
        // denominator. Distinct principal parts form a basis for degree < n.
        let mut matrix = vec![vec![q(0); n]; n];
        let mut column = 0;
        for (rate, order) in poles {
            let mut quotient = product.clone();
            let mut factorial = q(1);
            for k in 0..*order {
                quotient = b.divide_exact(&quotient, &shift(rate))?;
                if k > 0 {
                    factorial = b.multiply_scalar(&factorial, &q(k))?;
                }
                for (row, x) in matrix.iter_mut().zip(quotient.coefficients()) {
                    row[column] = b.multiply_scalar(&factorial, x)?;
                }
                column += 1;
            }
        }
        let mut rhs = numerator.coefficients().to_vec();
        rhs.resize(n, q(0));
        let LinearSystemSolution::Unique(x) = solve_rows(b, &matrix, &rhs)?.solution else {
            return Err(Error::InvalidCertificate);
        };
        let mut rebuilt = Poly::zero();
        let mut start = 0;
        for (rate, order) in poles {
            let polynomial = Poly::new(x[start..start + order].to_vec());
            start += order;
            if polynomial.is_zero() {
                continue;
            }
            let signal = Signal {
                polynomial,
                rate: rate.clone(),
            };
            let (num, den) = fraction(b, &signal)?;
            let scale = b.divide_exact(denominator, &den)?;
            let term = b.multiply(&num, &scale)?;
            rebuilt = b.add(&rebuilt, &term)?;
            let greater = match &abscissa {
                None => true,
                Some(old) => b.subtract_scalar(rate, old)?.numerator() > &Integer::zero(),
            };
            if greater {
                abscissa = Some(rate.clone());
            }
            signals.push(signal);
        }
        if rebuilt != *numerator {
            return Err(Error::InvalidCertificate);
        }
    }
    Ok(Inverse { signals, abscissa })
}

/// Causal convolution via the unilateral product theorem. Uniqueness
/// holds for these continuous right-hand branches of exponential order.
pub fn convolve(ctx: &EvaluationContext, x: &Signal, y: &Signal) -> Result<Inverse, Error> {
    admit(ctx, x, 6)?;
    admit(ctx, y, 6)?;
    let mut b = WorkBudget::new(ctx.limits());
    let (a, c) = fraction(&mut b, x)?;
    let (d, e) = fraction(&mut b, y)?;
    let numerator = b.multiply(&a, &d)?;
    let denominator = b.multiply(&c, &e)?;
    let mut poles = Vec::new();
    for signal in [x, y] {
        let order = signal.polynomial.coefficients().len();
        if order != 0 {
            poles.push((signal.rate.clone(), order));
        }
    }
    if poles.len() == 2 && x.rate == y.rate {
        let order = poles[1].1;
        poles[0].1 += order;
        poles.pop();
    }
    let result = decompose(&mut b, &numerator, &denominator, &poles)?;
    let mut initial = q(0);
    for signal in &result.signals {
        initial = b.add_scalar(&initial, &signal.polynomial.coefficients()[0])?;
    }
    if initial != q(0) {
        return Err(Error::InvalidCertificate);
    }
    Ok(result)
}

#[test]
fn pole_order_cancellation_and_convolution() {
    let ctx = EvaluationContext::default();
    let exponential = |rate| Signal {
        polynomial: constant(q(1)),
        rate,
    };
    let x = exponential(q(2));
    let same = convolve(&ctx, &x, &x).unwrap();
    assert_eq!(same.signals[0].polynomial.coefficients(), &[q(0), q(1)]);
    let mixed = convolve(&ctx, &x, &exponential(q(1))).unwrap();
    assert_eq!(mixed.signals[0], x);
    assert_eq!(mixed.signals[1].polynomial, constant(-q(1)));
    let den = Poly::new(vec![q(2), -q(3), q(1)]);
    let poles = [(q(1), 1), (q(2), 1)];
    let reduced = inverse(&ctx, &shift(&q(2)), &den, &poles).unwrap();
    assert_eq!(reduced.abscissa, Some(q(1)));
    assert!(inverse(&ctx, &den, &den, &poles).is_err());
    let zero = oscillatory(&ctx, &q(2), &q(0), Wave::Sine, 1).unwrap();
    assert_eq!(zero.abscissa, None);
    let cosine = oscillatory(&ctx, &q(2), &q(0), Wave::Cosine, 1).unwrap();
    let direct = laplace(&ctx, &same.signals[0]).unwrap();
    assert_eq!(cosine.function.numerator(), direct.function.numerator());
    assert_eq!(cosine.function.denominator(), direct.function.denominator());
}
