//! Real equal-period internal rates. Use growth g=1+i>0 instead of
//! discount v=1/g: clearing g^n reverses the cash-flow coefficients.
//! Translating an isolating interval by -1 preserves its exact width.
use super::*;
use crate::real_root_isolation::{enclosing_bound, variations};
use crate::{RationalPolynomial as Poly, SturmCountCertificate, SturmCountError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateError {
    InvalidInput,
    UnsupportedSize,
    InvalidCertificate,
    Evaluation(EvaluationError),
    Sturm(SturmCountError),
}

impl From<EvaluationError> for RateError {
    fn from(error: EvaluationError) -> Self {
        Self::Evaluation(error)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rates {
    /// None iff all flows vanish, so every i > -1 is a solution.
    /// Otherwise the certificate concerns square-free positive growth roots.
    pub growth_count: Option<SturmCountCertificate>,
    /// Open rational brackets for distinct rates, in increasing order.
    pub intervals: Vec<(Rational, Rational)>,
}

fn middle(b: &mut WorkBudget, left: &Rational, right: &Rational) -> Result<Rational, RateError> {
    let sum = b.add_scalar(left, right)?;
    Ok(b.quotient(&sum, &q(2))?)
}

/// All distinct real IRRs on i > -1, including even-multiplicity roots.
/// A finite nonzero constant has an empty list and a zero-count witness.
pub fn isolate(
    ctx: &EvaluationContext,
    flows: &[Rational],
    width: &Rational,
) -> Result<Rates, RateError> {
    if flows.len() > 17 {
        return Err(RateError::UnsupportedSize);
    }
    ctx.check_rational(width)?;
    if flows.is_empty() || width.numerator() <= &Integer::zero() {
        return Err(RateError::InvalidInput);
    }
    // The existing Sturm generator and its independent verifier each
    // consume a context allowance. Reserve one quarter apiece.
    let mut limits = ctx.limits();
    limits.max_work_units /= 2;
    let mut b = WorkBudget::new(limits);
    limits.max_work_units /= 2;
    let counter = EvaluationContext::new(limits);
    b.charge(flows.len() as u64)?;
    for x in flows {
        ctx.check_rational(x)?;
    }
    let Some(last) = flows.iter().rposition(|x| *x != q(0)) else {
        return Ok(Rates {
            growth_count: None,
            intervals: Vec::new(),
        });
    };
    // Omit trailing zero cash flows, which would only create roots at g=0.
    let source = Poly::new(flows[..=last].iter().rev().cloned().collect());
    ctx.check_polynomial(&source)?;
    let derivative = b.differentiate(&source)?;
    let repeated = b.gcd(&source, &derivative)?;
    let simple = b.divide_exact(&source, &repeated)?;
    let bound = enclosing_bound(&mut b, &simple)?;
    let count = counter
        .count_real_roots_sturm(&simple, &q(0), &bound)
        .map_err(RateError::Sturm)?;
    let start = (
        q(0),
        bound,
        count.lower_variations(),
        count.upper_variations(),
    );
    let mut pending = vec![start];
    let mut intervals = Vec::new();
    while let Some((left, right, lo, hi)) = pending.pop() {
        b.charge(1)?;
        if lo == hi {
            continue;
        }
        let span = b.subtract_scalar(&right, &left)?;
        if lo == hi + 1 && span <= *width && left != q(0) {
            let l = variations(&mut b, count.sequence(), &left)?;
            let r = variations(&mut b, count.sequence(), &right)?;
            if l != Some(lo) || r != Some(hi) {
                return Err(RateError::InvalidCertificate);
            }
            intervals.push((
                b.subtract_scalar(&left, &q(1))?,
                b.subtract_scalar(&right, &q(1))?,
            ));
            continue;
        }
        let mut split = middle(&mut b, &left, &right)?;
        let mid = loop {
            if let Some(v) = variations(&mut b, count.sequence(), &split)? {
                break v;
            }
            split = middle(&mut b, &left, &split)?;
        };
        if mid < hi || mid > lo {
            return Err(RateError::InvalidCertificate);
        }
        pending.push((split.clone(), right, mid, hi));
        pending.push((left, split, lo, mid));
    }
    if intervals.len() != count.root_count() {
        return Err(RateError::InvalidCertificate);
    }
    Ok(Rates {
        growth_count: Some(count),
        intervals,
    })
}

/// Positive price and nonnegative end payments, at least one positive.
/// Discounted price is strictly decreasing from infinity to zero, hence
/// exactly one admissible flat yield. No curve shift is inferred.
pub fn yield_to_maturity(
    ctx: &EvaluationContext,
    price: &Rational,
    payments: &[Rational],
    width: &Rational,
) -> Result<Rates, RateError> {
    if payments.len() > 16 {
        return Err(RateError::UnsupportedSize);
    }
    ctx.check_rational(price)?;
    if price.numerator() <= &Integer::zero() {
        return Err(RateError::InvalidInput);
    }
    for x in payments {
        ctx.check_rational(x)?;
        if x.numerator() < &Integer::zero() {
            return Err(RateError::InvalidInput);
        }
    }
    if payments.iter().all(|x| *x == q(0)) {
        return Err(RateError::InvalidInput);
    }
    let mut flows = vec![-price];
    flows.extend_from_slice(payments);
    let result = isolate(ctx, &flows, width)?;
    if result.intervals.len() != 1 {
        return Err(RateError::InvalidCertificate);
    }
    Ok(result)
}

#[test]
fn all_distinct_positive_growth_roots() {
    let ctx = EvaluationContext::default();
    let width = frac(1, 1000);
    let flows = [-q(100), q(230), -q(132), q(0)];
    let roots = isolate(&ctx, &flows, &width).unwrap();
    assert_eq!(roots.intervals.len(), 2);
    for ((lo, hi), exact) in roots.intervals.iter().zip([frac(1, 10), frac(1, 5)]) {
        assert!(lo < &exact && &exact < hi);
    }
    let double = isolate(&ctx, &[q(1), -q(2), q(1)], &width).unwrap();
    assert_eq!(double.intervals.len(), 1);
    assert!(double.intervals[0].0 < q(0) && double.intervals[0].1 > q(0));
    let empty = isolate(&ctx, &[q(0), q(2)], &width).unwrap();
    assert_eq!(empty.growth_count.unwrap().root_count(), 0);
    let all = isolate(&ctx, &[q(0)], &width).unwrap();
    assert!(all.growth_count.is_none());
    let bond = yield_to_maturity(&ctx, &q(100), &[q(90)], &width).unwrap();
    assert!(bond.intervals[0].1 < q(0));
}
