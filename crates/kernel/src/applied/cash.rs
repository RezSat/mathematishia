//! Deterministic accumulation, present values and level-payment schedules.
use super::*;

// Return v^n and the immediate annuity factor. Check against the
// geometric identity without dividing by a potentially zero interest rate.
fn factors(
    b: &mut WorkBudget,
    rate: &Rational,
    v: &Rational,
    n: usize,
) -> Result<(Rational, Rational), Error> {
    let mut power = q(1);
    let mut sum = q(0);
    for _ in 0..n {
        power = b.multiply_scalar(&power, v)?;
        sum = b.add_scalar(&sum, &power)?;
    }
    let interest = b.multiply_scalar(rate, &sum)?;
    check(b.add_scalar(&interest, &power)? == q(1))?;
    check(*rate != q(0) || sum == q(n))?;
    Ok((power, sum))
}

/// Returns accumulated principal and present value of n end payments.
pub fn level(
    ctx: &EvaluationContext,
    principal: &Rational,
    payment: &Rational,
    rate: &Rational,
    n: usize,
) -> Result<(Rational, Rational), Error> {
    if n > 128 {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_rational(principal)?;
    ctx.check_rational(payment)?;
    let mut b = WorkBudget::new(ctx.limits());
    let v = discount(ctx, &mut b, rate)?;
    let (power, sum) = factors(&mut b, rate, &v, n)?;
    let accumulated = b.quotient(principal, &power)?;
    let present = b.multiply_scalar(payment, &sum)?;
    Ok((accumulated, present))
}

/// Signed flows starting at time zero. Check Horner evaluation against
/// forward discounting, retaining interior and initial zero periods.
pub fn npv(
    ctx: &EvaluationContext,
    flows: &[Rational],
    rate: &Rational,
) -> Result<Rational, Error> {
    if flows.is_empty() {
        return Err(Error::InvalidInput);
    }
    if flows.len() > 17 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let v = discount(ctx, &mut b, rate)?;
    let mut value = q(0);
    for x in flows.iter().rev() {
        ctx.check_rational(x)?;
        let next = b.multiply_scalar(&v, &value)?;
        value = b.add_scalar(x, &next)?;
    }
    let mut sum = q(0);
    let mut factor = q(1);
    for (i, x) in flows.iter().enumerate() {
        if i > 0 {
            factor = b.multiply_scalar(&factor, &v)?;
        }
        let term = b.multiply_scalar(&factor, x)?;
        sum = b.add_scalar(&sum, &term)?;
    }
    check(sum == value)?;
    Ok(value)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instalment {
    pub interest: Rational,
    pub principal: Rational,
    pub closing: Rational,
}

/// Fixed payment and the schedule after each payment. The present value
/// and total principal are checked independently of the closing balance.
pub fn amortize(
    ctx: &EvaluationContext,
    principal: &Rational,
    rate: &Rational,
    n: usize,
) -> Result<(Rational, Vec<Instalment>), Error> {
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    if n > 360 {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_rational(principal)?;
    nonnegative(principal)?;
    let mut b = WorkBudget::new(ctx.limits());
    let v = discount(ctx, &mut b, rate)?;
    let (_, sum) = factors(&mut b, rate, &v, n)?;
    let payment = b.quotient(principal, &sum)?;
    let mut balance = principal.clone();
    let mut paid = q(0);
    let mut present = q(0);
    let mut schedule = Vec::with_capacity(n);
    for _ in 0..n {
        let interest = b.multiply_scalar(&balance, rate)?;
        let reduction = b.subtract_scalar(&payment, &interest)?;
        balance = b.subtract_scalar(&balance, &reduction)?;
        paid = b.add_scalar(&paid, &reduction)?;
        let due = b.add_scalar(&payment, &present)?;
        present = b.multiply_scalar(&due, &v)?;
        schedule.push(Instalment {
            interest,
            principal: reduction,
            closing: balance.clone(),
        });
    }
    check(balance == q(0) && paid == *principal && present == *principal)?;
    Ok((payment, schedule))
}

pub enum Curve<'a> {
    Flat(&'a Rational),
    /// Absolute time-zero discount factors at periods 1 through n.
    Factors(&'a [Rational]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    pub present: Rational,
    pub weighted_time: Rational,
    /// Modified duration and convexity only for a flat per-period yield.
    pub sensitivities: Option<(Rational, Rational)>,
}

/// Nonnegative end payments, including redemption in the last payment.
pub fn price(
    ctx: &EvaluationContext,
    flows: &[Rational],
    curve: Curve<'_>,
) -> Result<Price, Error> {
    if flows.len() > 360 {
        return Err(Error::UnsupportedSize);
    }
    if flows.is_empty() {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let flat = match curve {
        Curve::Flat(rate) => Some(discount(ctx, &mut b, rate)?),
        Curve::Factors(d) if d.len() != flows.len() => return Err(Error::InvalidInput),
        Curve::Factors(_) => None,
    };
    let mut factor = q(1);
    let mut present = q(0);
    let mut first = q(0);
    let mut second = q(0);
    for (i, flow) in flows.iter().enumerate() {
        ctx.check_rational(flow)?;
        nonnegative(flow)?;
        if let Some(v) = &flat {
            factor = b.multiply_scalar(&factor, v)?;
        } else if let Curve::Factors(d) = curve {
            ctx.check_rational(&d[i])?;
            if d[i].numerator() <= &Integer::zero() {
                return Err(Error::InvalidInput);
            }
            factor = d[i].clone();
        }
        let term = b.multiply_scalar(flow, &factor)?;
        present = b.add_scalar(&present, &term)?;
        let moment = b.multiply_scalar(&q(i + 1), &term)?;
        first = b.add_scalar(&first, &moment)?;
        if flat.is_some() {
            let curvature = b.multiply_scalar(&q(i + 2), &moment)?;
            second = b.add_scalar(&second, &curvature)?;
        }
    }
    if present == q(0) {
        return Err(Error::Undefined);
    }
    let weighted_time = b.quotient(&first, &present)?;
    let sensitivities = if let Some(v) = flat {
        let modified = b.multiply_scalar(&weighted_time, &v)?;
        let normalized = b.quotient(&second, &present)?;
        let vv = b.multiply_scalar(&v, &v)?;
        let convexity = b.multiply_scalar(&normalized, &vv)?;
        Some((modified, convexity))
    } else {
        None
    };
    Ok(Price {
        present,
        weighted_time,
        sensitivities,
    })
}

#[test]
fn timing_and_rate_limits() {
    let ctx = EvaluationContext::default();
    let i = frac(1, 10);
    let (payment, rows) = amortize(&ctx, &q(100), &i, 2).unwrap();
    assert_eq!(payment, frac(1210, 21));
    assert_eq!(rows[1].closing, q(0));
    assert_eq!(amortize(&ctx, &q(100), &q(0), 4).unwrap().0, q(25));
    let zero = level(&ctx, &q(3), &q(7), &i, 0).unwrap();
    assert_eq!(zero, (q(3), q(0)));
    let flows = [frac(-100, 1), q(230), frac(-132, 1)];
    assert_eq!(npv(&ctx, &flows, &i), Ok(q(0)));
    assert_eq!(npv(&ctx, &flows, &frac(1, 5)), Ok(q(0)));
    assert_eq!(npv(&ctx, &flows, &frac(-1, 1)), Err(Error::InvalidInput));
    let bond = price(&ctx, &[q(0), q(100)], Curve::Flat(&i)).unwrap();
    assert_eq!(bond.present, frac(10000, 121));
    assert_eq!(bond.sensitivities, Some((frac(20, 11), frac(600, 121))));
    let factors = [q(1), frac(1, 2)];
    let dated = price(&ctx, &[q(1), q(2)], Curve::Factors(&factors)).unwrap();
    assert_eq!(dated.weighted_time, frac(3, 2));
    assert_eq!(dated.sensitivities, None);
}
