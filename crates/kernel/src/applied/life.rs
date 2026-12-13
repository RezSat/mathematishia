//! Discrete term insurance. The supplied cohort begins at issue and ends
//! at maturity. No interpolation or extrapolation, expenses or profit.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    pub survival: Vec<Rational>,
    pub deaths: Vec<Rational>,
    pub insurance: Rational,
    pub annuity_due: Rational,
    pub endowment: Rational,
    pub premium: Rational,
    /// Conditional on survival, just before each premium and at maturity.
    /// None means that the conditioning event has probability zero.
    pub reserves: Vec<Option<Rational>>,
}

/// End-of-year death benefit, level premium payable in advance while alive.
/// Insurance and endowment factors are for a unit benefit. The endowment
/// is reported separately and does not enter the term premium.
pub fn term(
    ctx: &EvaluationContext,
    lives: &[Rational],
    rate: &Rational,
    benefit: &Rational,
) -> Result<Term, Error> {
    if lives.len() < 2 {
        return Err(Error::InvalidInput);
    }
    if lives.len() > 121 {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_rational(benefit)?;
    nonnegative(benefit)?;
    let mut b = WorkBudget::new(ctx.limits());
    let v = discount(ctx, &mut b, rate)?;
    let mut survival = Vec::new();
    for count in lives {
        ctx.check_rational(count)?;
        nonnegative(count)?;
        if lives[0] == q(0) {
            return Err(Error::Undefined);
        }
        survival.push(b.quotient(count, &lives[0])?);
    }
    let n = lives.len() - 1;
    let mut deaths = Vec::new();
    let mut annuity_due = q(0);
    let mut insurance = q(0);
    let mut power = q(1);
    let mut mass = survival[n].clone();
    for pair in survival.windows(2) {
        let death = b.subtract_scalar(&pair[0], &pair[1])?;
        nonnegative(&death)?;
        mass = b.add_scalar(&mass, &death)?;
        let due = b.multiply_scalar(&power, &pair[0])?;
        annuity_due = b.add_scalar(&annuity_due, &due)?;
        power = b.multiply_scalar(&power, &v)?;
        let claim = b.multiply_scalar(&power, &death)?;
        insurance = b.add_scalar(&insurance, &claim)?;
        deaths.push(death);
    }
    check(mass == q(1))?;
    let endowment = b.multiply_scalar(&power, &survival[n])?;
    let claims = b.multiply_scalar(&insurance, benefit)?;
    let premium = b.quotient(&claims, &annuity_due)?;

    // Recurse on cohort-weighted reserves so extinction never requires
    // evaluating a conditional probability with zero denominator.
    let mut reserves = vec![None; lives.len()];
    let mut weighted = q(0);
    for t in (0..=n).rev() {
        if t < n {
            let claim = b.multiply_scalar(&deaths[t], benefit)?;
            let future = b.add_scalar(&claim, &weighted)?;
            let discounted = b.multiply_scalar(&future, &v)?;
            let income = b.multiply_scalar(&survival[t], &premium)?;
            weighted = b.subtract_scalar(&discounted, &income)?;
        }
        if survival[t] != q(0) {
            reserves[t] = Some(b.quotient(&weighted, &survival[t])?);
        } else {
            check(weighted == q(0))?;
        }
    }
    check(weighted == q(0))?;
    Ok(Term {
        survival,
        deaths,
        insurance,
        annuity_due,
        endowment,
        premium,
        reserves,
    })
}

#[test]
fn conditioning_and_equivalence() {
    let ctx = EvaluationContext::default();
    let lives = [q(100), q(80), q(60)];
    let fit = term(&ctx, &lives, &q(0), &q(100)).unwrap();
    assert_eq!(fit.annuity_due, frac(9, 5));
    assert_eq!(fit.insurance, frac(2, 5));
    assert_eq!(fit.endowment, frac(3, 5));
    assert_eq!(fit.premium, frac(200, 9));
    assert_eq!(fit.reserves[1], Some(frac(25, 9)));
    let extinct = term(&ctx, &[q(1), q(0), q(0)], &q(0), &q(1)).unwrap();
    assert_eq!(extinct.reserves, [Some(q(0)), None, None]);
    assert_eq!(
        term(&ctx, &[q(1), q(2)], &q(0), &q(1)),
        Err(Error::InvalidInput)
    );
}
