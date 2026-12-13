//! Enumerated probability spaces with outcome IDs 0..masses.len().
//! Boolean event masks and one hypothesis label per outcome enforce
//! unique membership, including outcomes with zero probability.
use super::*;

pub mod empirical;

fn prepare(ctx: &EvaluationContext, masses: &[Rational]) -> Result<WorkBudget, Error> {
    if masses.is_empty() {
        return Err(Error::InvalidInput);
    }
    if masses.len() > 1024 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut total = q(0);
    for p in masses {
        probability(ctx, &mut b, p)?;
        total = b.add_scalar(&total, p)?;
    }
    if total != q(1) {
        return Err(Error::InvalidInput);
    }
    Ok(b)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conditional {
    pub joint: Rational,
    pub evidence: Rational,
    pub conditional: Rational,
}

pub fn conditional(
    ctx: &EvaluationContext,
    masses: &[Rational],
    event: &[bool],
    given: &[bool],
) -> Result<Conditional, Error> {
    if masses.len() != event.len() || masses.len() != given.len() {
        return Err(Error::InvalidInput);
    }
    let mut b = prepare(ctx, masses)?;
    let (mut evidence, mut joint) = (q(0), q(0));
    for (i, p) in masses.iter().enumerate() {
        if given[i] {
            evidence = b.add_scalar(&evidence, p)?;
            if event[i] {
                joint = b.add_scalar(&joint, p)?;
            }
        }
    }
    if evidence.numerator().is_zero() {
        return Err(Error::Undefined);
    }
    let conditional = b.quotient(&joint, &evidence)?;
    require(b.multiply_scalar(&conditional, &evidence)? == joint)?;
    Ok(Conditional {
        joint,
        evidence,
        conditional,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bayes {
    pub prior: Vec<Rational>,
    pub joint: Vec<Rational>,
    pub evidence: Rational,
    pub posterior: Vec<Rational>,
}

pub fn bayes(
    ctx: &EvaluationContext,
    masses: &[Rational],
    given: &[bool],
    labels: &[usize],
    groups: usize,
) -> Result<Bayes, Error> {
    if groups > 32 {
        return Err(Error::UnsupportedSize);
    }
    if masses.len() != given.len() || masses.len() != labels.len() || groups == 0 {
        return Err(Error::InvalidInput);
    }
    let mut b = prepare(ctx, masses)?;
    let mut seen = vec![false; groups];
    let mut prior = vec![q(0); groups];
    let mut joint = vec![q(0); groups];
    let mut evidence = q(0);
    for (i, p) in masses.iter().enumerate() {
        let g = labels[i];
        if g >= groups {
            return Err(Error::InvalidInput);
        }
        seen[g] = true;
        prior[g] = b.add_scalar(&prior[g], p)?;
        if given[i] {
            joint[g] = b.add_scalar(&joint[g], p)?;
            evidence = b.add_scalar(&evidence, p)?;
        }
    }
    if seen.contains(&false) {
        return Err(Error::InvalidInput);
    }
    if evidence.numerator().is_zero() {
        return Err(Error::Undefined);
    }
    let mut posterior = Vec::with_capacity(groups);
    let mut total = q(0);
    for (mass, p) in joint.iter().zip(&prior) {
        let post = b.quotient(mass, &evidence)?;
        require(le(&mut b, mass, p)? && b.multiply_scalar(&post, &evidence)? == *mass)?;
        total = b.add_scalar(&total, &post)?;
        posterior.push(post);
    }
    require(total == q(1))?;
    Ok(Bayes {
        prior,
        joint,
        evidence,
        posterior,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moments {
    /// E[X^j] for j=0..8, with the order-zero moment equal to one.
    pub raw: Vec<Rational>,
    pub variance: Rational,
}

pub fn moments(
    ctx: &EvaluationContext,
    masses: &[Rational],
    values: &[Rational],
) -> Result<Moments, Error> {
    if masses.len() != values.len() {
        return Err(Error::InvalidInput);
    }
    let mut b = prepare(ctx, masses)?;
    let mut raw = vec![q(0); 9];
    for (p, x) in masses.iter().zip(values) {
        admit(ctx, &mut b, x)?;
        let mut term = p.clone();
        for (j, slot) in raw.iter_mut().enumerate() {
            if j > 0 {
                term = b.multiply_scalar(&term, x)?;
            }
            *slot = b.add_scalar(slot, &term)?;
        }
    }
    let mean_sq = square(&mut b, &raw[1])?;
    let variance = b.subtract_scalar(&raw[2], &mean_sq)?;
    let mut centered = q(0);
    for (p, x) in masses.iter().zip(values) {
        if !p.numerator().is_zero() {
            let delta = b.subtract_scalar(x, &raw[1])?;
            let sq = square(&mut b, &delta)?;
            let term = b.multiply_scalar(p, &sq)?;
            centered = b.add_scalar(&centered, &term)?;
        }
    }
    require(raw[0] == q(1) && variance == centered)?;
    Ok(Moments { raw, variance })
}

#[test]
fn posterior_and_zero_mass() {
    let c = EvaluationContext::default();
    let p = [9, 1, 18, 72, 0].map(|n| frac(n, 100));
    let event = [true, false, true, false, true];
    let labels = [0, 0, 1, 1, 2];
    let r = bayes(&c, &p, &event, &labels, 3).unwrap();
    assert_eq!(r.posterior, [frac(1, 3), frac(2, 3), q(0)]);
    assert!(bayes(&c, &p, &event, &labels, 4).is_err());
    let empty = conditional(&c, &p, &event, &[false; 5]);
    assert_eq!(empty, Err(Error::Undefined));
    let m = moments(&c, &[frac(1, 2), frac(1, 2)], &[q(0), q(2)]).unwrap();
    assert_eq!(m.variance, q(1));
    assert_eq!(m.raw[8], q(128));
}
