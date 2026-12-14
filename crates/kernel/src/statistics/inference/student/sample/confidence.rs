//! Two-sided Student-reference confidence endpoint enclosures.
use super::*;
use crate::statistics::inference::student::inverse::{self, Law, Quantile};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub critical: Quantile,
    pub standard_error: SqrtEnclosure,
    pub lower_endpoint: RationalInterval,
    pub upper_endpoint: RationalInterval,
}

impl Bounds {
    /// Contains the entire mathematical reference interval.
    pub fn conservative(&self) -> (&Rational, &Rational) {
        (self.lower_endpoint.lower(), self.upper_endpoint.upper())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confidence {
    pub estimate: Rational,
    pub se_squared: Rational,
    pub degrees: Rational,
    pub approximate_reference: bool,
    /// Absent for fractional or out-of-domain degrees of freedom.
    pub bounds: Option<Box<Bounds>>,
}

#[derive(Clone, Copy, Debug)]
pub struct ConfidenceRequest<'a> {
    pub samples: Samples<'a>,
    pub alpha: &'a Rational,
    pub critical_width: &'a Rational,
    pub root_precision: u32,
}

fn calculate_confidence(
    ctx: &EvaluationContext,
    m: &mut Meter,
    req: ConfidenceRequest<'_>,
    supplied: Option<&Confidence>,
) -> Result<Confidence, IntervalError> {
    probability(ctx, req.alpha)?;
    admit_width(ctx, req.critical_width)?;
    if *req.alpha == integer(0) || *req.alpha == integer(1) {
        return Err(IntervalError::Undefined);
    }
    if !(1..=256).contains(&req.root_precision) {
        return Err(IntervalError::InvalidPrecision);
    }
    let (estimate, se_squared, degrees) = sample_summary(ctx, m, req.samples)?;
    let approximate_reference = matches!(req.samples, Samples::Welch(..));
    let df = if degrees.denominator().is_one() {
        degrees
            .numerator()
            .try_i64()
            .filter(|n| (1..=16).contains(n))
            .map(|n| n as u32)
    } else {
        None
    };
    let bounds = if let Some(df) = df {
        let half_alpha = rop(m, req.alpha, &integer(2), Divide)?;
        let p = rop(m, &integer(1), &half_alpha, Subtract)?;
        let law = Law::Student { df };
        let old = if let Some(s) = supplied {
            Some(
                s.bounds
                    .as_deref()
                    .ok_or(IntervalError::InvalidCertificate)?,
            )
        } else {
            None
        };
        let (critical, standard_error) = if let Some(s) = old {
            inverse::check_quantile(ctx, m, law, &p, req.critical_width, &s.critical)?;
            verify_sqrt_with_meter(ctx, &se_squared, req.root_precision, &s.standard_error, m)?;
            (s.critical.clone(), s.standard_error.clone())
        } else {
            (
                inverse::quantile_with_meter(ctx, m, law, &p, req.critical_width)?,
                sqrt_with_meter(ctx, &se_squared, req.root_precision, m)?,
            )
        };
        let Quantile::Finite(b) = &critical else {
            return Err(IntervalError::InvalidCertificate);
        };
        // The critical value is strictly positive since p>1/2.
        let zero = integer(0);
        let lo = if b.lower.argument.numerator() < &Integer::zero() {
            &zero
        } else {
            &b.lower.argument
        };
        require(b.upper.argument.numerator() > &Integer::zero())?;
        let margin_lo = rop(m, lo, standard_error.interval.lower(), Multiply)?;
        let margin_hi = rop(
            m,
            &b.upper.argument,
            standard_error.interval.upper(),
            Multiply,
        )?;
        let lower_lo = rop(m, &estimate, &margin_hi, Subtract)?;
        let lower_hi = rop(m, &estimate, &margin_lo, Subtract)?;
        let upper_lo = rop(m, &estimate, &margin_lo, Add)?;
        let upper_hi = rop(m, &estimate, &margin_hi, Add)?;
        let lower_endpoint = interval(m, lower_lo, lower_hi)?;
        let upper_endpoint = interval(m, upper_lo, upper_hi)?;
        admit_interval(ctx, &lower_endpoint)?;
        admit_interval(ctx, &upper_endpoint)?;
        Some(Box::new(Bounds {
            critical,
            standard_error,
            lower_endpoint,
            upper_endpoint,
        }))
    } else {
        None
    };
    let result = Confidence {
        estimate,
        se_squared,
        degrees,
        approximate_reference,
        bounds,
    };
    if let Some(s) = supplied {
        ctx.check_rational(&s.estimate)?;
        ctx.check_rational(&s.se_squared)?;
        ctx.check_rational(&s.degrees)?;
        if let Some(b) = &s.bounds {
            admit_interval(ctx, &b.lower_endpoint)?;
            admit_interval(ctx, &b.upper_endpoint)?;
        }
        require(*s == result)?;
    }
    Ok(result)
}

/// Exact reference interval for one-sample, paired and common-variance
/// models, approximate Welch reference when its exact df is admitted.
/// A coarse critical bracket is retained explicitly, not rounded.
pub fn confidence_interval(
    ctx: &EvaluationContext,
    request: ConfidenceRequest<'_>,
) -> Result<Confidence, IntervalError> {
    calculate_confidence(ctx, &mut Meter::new(ctx), request, None)
}

pub fn verify_confidence(
    ctx: &EvaluationContext,
    request: ConfidenceRequest<'_>,
    proof: &Confidence,
) -> Result<(), IntervalError> {
    calculate_confidence(ctx, &mut Meter::new(ctx), request, Some(proof))?;
    Ok(())
}

#[test]
fn exact_cauchy_critical_and_fractional_welch() {
    let c = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let data = [integer(0), integer(2)];
    let alpha = f(1, 2);
    let w = f(1, 8);
    let req = ConfidenceRequest {
        samples: Samples::One(&data),
        alpha: &alpha,
        critical_width: &w,
        root_precision: 8,
    };
    let mut result = confidence_interval(&c, req).unwrap();
    assert_eq!(result.estimate, integer(1));
    assert_eq!(result.se_squared, integer(1));
    let bounds = result.bounds.as_ref().unwrap();
    assert_eq!(bounds.conservative(), (&integer(0), &integer(2)));
    verify_confidence(&c, req, &result).unwrap();
    result.estimate = integer(2);
    assert!(verify_confidence(&c, req, &result).is_err());
    let l = [integer(1), integer(2), integer(3)];
    let r = [integer(0), integer(2), integer(4)];
    let v = confidence_interval(
        &c,
        ConfidenceRequest {
            samples: Samples::Welch(&l, &r),
            ..req
        },
    )
    .unwrap();
    assert_eq!(v.degrees, f(50, 17));
    assert!(v.bounds.is_none());
}
