//! Finite-state prospective reserves, with an independent forward check.
//! All amounts are signed outflows. Transition benefits are paid at the
//! end of the period, immediately before the next state's start payment.
use super::*;

pub struct Period {
    pub discount: Rational,
    pub start: Vec<Rational>,
    pub transition: Vec<Vec<Rational>>,
    pub benefit: Vec<Vec<Rational>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    pub reserves: Vec<Vec<Rational>>,
    pub distributions: Vec<Vec<Rational>>,
    pub present: Rational,
}

fn distribution(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    row: &[Rational],
) -> Result<(), Error> {
    let mut sum = q(0);
    for x in row {
        ctx.check_rational(x)?;
        nonnegative(x)?;
        sum = b.add_scalar(&sum, x)?;
    }
    if sum != q(1) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn dot(b: &mut WorkBudget, x: &[Rational], y: &[Rational]) -> Result<Rational, Error> {
    check(x.len() == y.len())?;
    let mut sum = q(0);
    for (a, c) in x.iter().zip(y) {
        let term = b.multiply_scalar(a, c)?;
        sum = b.add_scalar(&sum, &term)?;
    }
    Ok(sum)
}

/// The caller supplies one consistent state order for every period.
/// Reserves include the current start payment. The final row is maturity.
pub fn project(
    ctx: &EvaluationContext,
    initial: &[Rational],
    periods: &[Period],
    terminal: &[Rational],
) -> Result<Projection, Error> {
    let n = initial.len();
    if n > 8 || periods.len() > 120 {
        return Err(Error::UnsupportedSize);
    }
    if n == 0 || terminal.len() != n {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    distribution(ctx, &mut b, initial)?;
    for x in terminal {
        ctx.check_rational(x)?;
    }
    for p in periods {
        ctx.check_rational(&p.discount)?;
        if p.discount.numerator() <= &Integer::zero()
            || p.start.len() != n
            || p.transition.len() != n
            || p.benefit.len() != n
        {
            return Err(Error::InvalidInput);
        }
        for (row, amounts) in p.transition.iter().zip(&p.benefit) {
            if row.len() != n || amounts.len() != n {
                return Err(Error::InvalidInput);
            }
            distribution(ctx, &mut b, row)?;
            for x in amounts {
                ctx.check_rational(x)?;
            }
        }
        for x in &p.start {
            ctx.check_rational(x)?;
        }
    }

    let mut reserves = vec![terminal.to_vec()];
    for p in periods.iter().rev() {
        let next = reserves.last().ok_or(Error::InvalidCertificate)?;
        let mut values = Vec::new();
        for (i, row) in p.transition.iter().enumerate() {
            let mut future = q(0);
            for (j, probability) in row.iter().enumerate() {
                let amount = b.add_scalar(&p.benefit[i][j], &next[j])?;
                let term = b.multiply_scalar(probability, &amount)?;
                future = b.add_scalar(&future, &term)?;
            }
            let pv = b.multiply_scalar(&p.discount, &future)?;
            values.push(b.add_scalar(&p.start[i], &pv)?);
        }
        reserves.push(values);
    }
    reserves.reverse();
    let present = dot(&mut b, initial, &reserves[0])?;
    let mut distributions = vec![initial.to_vec()];
    let mut factor = q(1);
    let mut paid = q(0);
    for (t, p) in periods.iter().enumerate() {
        let current = &distributions[t];
        let start = dot(&mut b, current, &p.start)?;
        let due = b.multiply_scalar(&factor, &start)?;
        paid = b.add_scalar(&paid, &due)?;
        factor = b.multiply_scalar(&factor, &p.discount)?;
        let mut next = vec![q(0); n];
        let mut claims = q(0);
        for (i, origin) in current.iter().enumerate() {
            for (j, destination) in next.iter_mut().enumerate() {
                let joint = b.multiply_scalar(origin, &p.transition[i][j])?;
                *destination = b.add_scalar(destination, &joint)?;
                let claim = b.multiply_scalar(&joint, &p.benefit[i][j])?;
                claims = b.add_scalar(&claims, &claim)?;
            }
        }
        distribution(ctx, &mut b, &next)?;
        let end = b.multiply_scalar(&factor, &claims)?;
        paid = b.add_scalar(&paid, &end)?;
        let remaining = dot(&mut b, &next, &reserves[t + 1])?;
        let value = b.multiply_scalar(&factor, &remaining)?;
        check(b.add_scalar(&paid, &value)? == present)?;
        distributions.push(next);
    }
    Ok(Projection {
        reserves,
        distributions,
        present,
    })
}

#[test]
fn absorbing_death_matches_term_model() {
    let ctx = EvaluationContext::default();
    let mut periods = [5, 4].map(|d| Period {
        discount: q(1),
        start: vec![frac(-200, 9), q(0)],
        transition: vec![vec![frac(d - 1, d), frac(1, d)], vec![q(0), q(1)]],
        benefit: vec![vec![q(0), q(100)], vec![q(0), q(0)]],
    });
    let start = [q(1), q(0)];
    let end = [q(0), q(0)];
    let fit = project(&ctx, &start, &periods, &end).unwrap();
    assert_eq!(fit.present, q(0));
    assert_eq!(fit.reserves[1][0], frac(25, 9));
    assert_eq!(fit.distributions[2][0], frac(3, 5));
    periods[0].transition[0][0] = q(1);
    assert_eq!(
        project(&ctx, &start, &periods, &end),
        Err(Error::InvalidInput)
    );
}
