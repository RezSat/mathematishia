//! Real power-series certificates. The caller selects the last retained
//! index, not a number of decimal places. A failed tail test is not evidence
//! of divergence. No analytic continuation or branch selection is attempted.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sum {
    pub partial: Rational,
    pub next: Rational,
    /// Upper bound on all subsequent absolute term ratios.
    pub ratio: Rational,
    pub enclosure: Enclosure,
}

fn enclose(
    b: &mut WorkBudget,
    partial: Rational,
    next: Rational,
    ratio: Rational,
) -> Result<Sum, Error> {
    if ratio.numerator() >= ratio.denominator() {
        return Err(Error::UnsupportedAnsatz);
    }
    let gap = b.subtract_scalar(&q(1), &ratio)?;
    let radius = b.quotient(&abs(&next), &gap)?;
    let lower = b.subtract_scalar(&partial, &radius)?;
    let upper = b.add_scalar(&partial, &radius)?;
    Ok(Sum {
        partial,
        next,
        ratio,
        enclosure: Enclosure { lower, upper },
    })
}

fn series(
    b: &mut WorkBudget,
    top: &[Rational],
    bottom: &[Rational],
    z: &Rational,
    initial: Rational,
    last: usize,
) -> Result<Sum, Error> {
    let mut term = initial;
    let mut partial = q(0);
    for i in 0..=last {
        partial = b.add_scalar(&partial, &term)?;
        term = b.multiply_scalar(&term, z)?;
        for a in top {
            let factor = b.add_scalar(a, &q(i))?;
            term = b.multiply_scalar(&term, &factor)?;
        }
        if term == q(0) {
            return enclose(b, partial, term, q(0));
        }
        for d in bottom {
            let factor = b.add_scalar(d, &q(i))?;
            term = b.quotient(&term, &factor)?;
        }
        term = b.quotient(&term, &q(i + 1))?;
    }

    // Pair each numerator with a denominator, including the factorial.
    // For k >= last+1 and k+d > 0, (k+a)/(k+d) moves monotonically
    // toward one. Its absolute value is bounded by the larger endpoint
    // magnitude, even if k+a changes sign. Unpaired reciprocals decrease.
    let start = q(last + 1);
    let mut ratio = abs(z);
    for (j, d) in bottom.iter().chain([&q(1)]).enumerate() {
        let divisor = b.add_scalar(&start, d)?;
        if divisor.numerator() <= &Integer::zero() {
            return Err(Error::UnsupportedAnsatz);
        }
        if let Some(a) = top.get(j) {
            let numerator = b.add_scalar(&start, a)?;
            let factor = b.quotient(&abs(&numerator), &divisor)?;
            if factor.numerator() > factor.denominator() {
                ratio = b.multiply_scalar(&ratio, &factor)?;
            }
        } else {
            ratio = b.quotient(&ratio, &divisor)?;
        }
    }
    enclose(b, partial, term, ratio)
}

/// Real pFq for p <= q+1. A terminating numerator does not legalize
/// a nonpositive integer denominator parameter.
pub fn hypergeometric(
    ctx: &EvaluationContext,
    top: &[Rational],
    bottom: &[Rational],
    z: &Rational,
    last: usize,
) -> Result<Sum, Error> {
    if top.len() > 4 || bottom.len() > 4 || top.len() > bottom.len() + 1 || last > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for x in top.iter().chain(bottom).chain([z]) {
        admit(ctx, &mut b, x)?;
    }
    for d in bottom {
        if d.denominator().is_one() && d.numerator() <= &Integer::zero() {
            return Err(Error::InvalidInput);
        }
    }
    series(&mut b, top, bottom, z, q(1), last)
}

/// J_n(x) = (x/2)^n / n! times 0F1(; n+1; -x^2/4).
pub fn bessel_j(
    ctx: &EvaluationContext,
    n: usize,
    x: &Rational,
    last: usize,
) -> Result<Sum, Error> {
    if n > 16 || last > 512 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, x)?;
    let excess = b.subtract_scalar(&abs(x), &q(16))?;
    if excess.numerator() > &Integer::zero() {
        return Err(Error::UnsupportedSize);
    }
    let half = b.quotient(x, &q(2))?;
    let z = -b.multiply_scalar(&half, &half)?;
    let mut initial = q(1);
    for j in 1..=n {
        let product = b.multiply_scalar(&initial, &half)?;
        initial = b.quotient(&product, &q(j))?;
    }
    series(&mut b, &[], &[q(n + 1)], &z, initial, last)
}

/// Complete elliptic integrals K(m), E(m), each divided by pi/2.
/// The parameter is m, not its square root. The common scale stays symbolic.
pub fn elliptic(ctx: &EvaluationContext, m: &Rational, last: usize) -> Result<(Sum, Sum), Error> {
    if last > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, m)?;
    if m.numerator() < &Integer::zero() || m.numerator() >= m.denominator() {
        return Err(Error::InvalidInput);
    }
    let half = b.quotient(&q(1), &q(2))?;
    let mut top = [half.clone(), half.clone()];
    let k = series(&mut b, &top, &[q(1)], m, q(1), last)?;
    top[0] = -half;
    let e = series(&mut b, &top, &[q(1)], m, q(1), last)?;
    Ok((k, e))
}

/// Li_s(z) in the open unit disk. For z=1 and s>1 use p_series.
pub fn polylog(ctx: &EvaluationContext, s: u32, z: &Rational, last: usize) -> Result<Sum, Error> {
    if s > 16 || last > 8192 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, z)?;
    let ratio = abs(z);
    if s == 0 || ratio.numerator() >= ratio.denominator() {
        return Err(Error::InvalidInput);
    }
    let mut partial = q(0);
    let mut numerator = z.clone();
    for k in 1..=last {
        let divisor = power(&mut b, &q(k), s)?;
        let term = b.quotient(&numerator, &divisor)?;
        partial = b.add_scalar(&partial, &term)?;
        numerator = b.multiply_scalar(&numerator, z)?;
    }
    let divisor = power(&mut b, &q(last + 1), s)?;
    let next = b.quotient(&numerator, &divisor)?;
    enclose(&mut b, partial, next, ratio)
}

#[test]
fn termination_parity_and_signed_tails() {
    let ctx = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let polynomial = hypergeometric(&ctx, &[-q(2)], &[], &q(3), 2).unwrap();
    assert_eq!(polynomial.enclosure.lower, q(4));
    assert_eq!(polynomial.enclosure.upper, q(4));
    assert!(hypergeometric(&ctx, &[q(0)], &[q(0)], &q(1), 1).is_err());
    let pos = bessel_j(&ctx, 1, &q(2), 4).unwrap();
    let neg = bessel_j(&ctx, 1, &-q(2), 4).unwrap();
    assert_eq!(pos.enclosure.lower, -neg.enclosure.upper);
    assert_eq!(bessel_j(&ctx, 0, &q(0), 0).unwrap().partial, q(1));
    let (k, e) = elliptic(&ctx, &f(1, 2), 1).unwrap();
    assert_eq!(k.partial, f(9, 8));
    assert_eq!(e.partial, f(7, 8));
    let li = polylog(&ctx, 2, &f(-1, 2), 2).unwrap();
    assert_eq!(li.partial, f(-7, 16));
    assert_eq!(li.next, f(-1, 72));
    assert!(polylog(&ctx, 1, &q(1), 8).is_err());
}
