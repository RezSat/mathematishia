//! Coordinatewise enclosures for valid marginal p-values. Bonferroni and
//! Holm control familywise error under arbitrary dependence. BH controls
//! false discovery rate here under the caller's independence assumption.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Bonferroni,
    Holm,
    BenjaminiHochbergIndependent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Reject,
    DoNotReject,
    Uncertain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    pub lower: Rational,
    pub upper: Rational,
    pub decision: Decision,
}

fn endpoint(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    values: &[Rational],
    method: Method,
) -> Result<Vec<Rational>, Error> {
    match method {
        Method::Bonferroni => Ok(adjust_with_budget(ctx, b, values)?.bonferroni),
        Method::Holm => Ok(adjust_with_budget(ctx, b, values)?.holm),
        Method::BenjaminiHochbergIndependent => {
            let n = values.len();
            let order = sorted(b, values)?;
            let mut result = vec![q(0); n];
            let mut best = q(1);
            for (rank, i) in order.into_iter().enumerate().rev() {
                let scaled = b.multiply_scalar(&values[i], &q(n))?;
                let candidate = b.quotient(&scaled, &q(rank + 1))?;
                if le(b, &candidate, &best)? {
                    best = candidate;
                }
                require(le(b, &values[i], &best)?)?;
                result[i] = best.clone();
            }
            Ok(result)
        }
    }
}

/// Increase one p at a time. Within each fixed ordering the prefix maxima
/// and suffix minima are monotone. At a crossing, tied adjusted values
/// coincide, so the indexed maps remain monotone across ordering changes.
pub fn adjust_intervals(
    ctx: &EvaluationContext,
    intervals: &[(Rational, Rational)],
    alpha: &Rational,
    method: Method,
) -> Result<Vec<Bound>, Error> {
    if intervals.is_empty() {
        return Err(Error::InvalidInput);
    }
    if intervals.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    probability(ctx, &mut b, alpha)?;
    if *alpha == q(0) || *alpha == q(1) {
        return Err(Error::InvalidInput);
    }
    for (lo, hi) in intervals {
        probability(ctx, &mut b, lo)?;
        probability(ctx, &mut b, hi)?;
        if !le(&mut b, lo, hi)? {
            return Err(Error::InvalidInput);
        }
    }
    let (lo, hi): (Vec<_>, Vec<_>) = intervals.iter().cloned().unzip();
    let lows = endpoint(ctx, &mut b, &lo, method)?;
    let highs = endpoint(ctx, &mut b, &hi, method)?;
    let mut result = Vec::new();
    for (lower, upper) in lows.into_iter().zip(highs) {
        require(le(&mut b, &lower, &upper)?)?;
        let decision = if le(&mut b, &upper, alpha)? {
            Decision::Reject
        } else if le(&mut b, &lower, alpha)? {
            Decision::Uncertain
        } else {
            Decision::DoNotReject
        };
        result.push(Bound {
            lower,
            upper,
            decision,
        });
    }
    Ok(result)
}

#[test]
fn crossing_orders_and_inclusive_cutoff() {
    let ctx = EvaluationContext::default();
    let p = |x| frac(x, 100);
    let ranges = [(p(1), p(8)), (p(4), p(4)), (p(3), p(3))];
    let method = Method::BenjaminiHochbergIndependent;
    let bh = adjust_intervals(&ctx, &ranges, &p(4), method).unwrap();
    assert_eq!(bh[0].lower, p(3));
    assert_eq!(bh[1].lower, p(4));
    assert_eq!(bh[2].upper, p(6));
    assert_eq!(bh[0].decision, Decision::Uncertain);
    let holm = adjust_intervals(&ctx, &ranges, &p(6), Method::Holm).unwrap();
    assert_eq!(holm[1].lower, p(6));
    assert_eq!(holm[1].upper, p(9));
    let bad = [(p(5), p(2))];
    assert_eq!(
        adjust_intervals(&ctx, &bad, &p(4), method),
        Err(Error::InvalidInput)
    );
}
