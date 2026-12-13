//! Right-continuous Kaplan–Meier steps for independent right censoring,
//! common entry at zero and events preceding withdrawals at tied times.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub time: Rational,
    pub at_risk: usize,
    pub events: usize,
    pub censored: usize,
    pub survival: Rational,
    /// None at a terminal all-event jump, where Greenwood is singular.
    pub variance: Option<Rational>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub steps: Vec<Step>,
    pub median: Option<Rational>,
    pub restricted_mean: Rational,
}

/// Integrate through tau, without extrapolation beyond the last observation.
/// Each true flag denotes an event, each false flag a censoring.
pub fn kaplan_meier(
    ctx: &EvaluationContext,
    times: &[Rational],
    events: &[bool],
    tau: &Rational,
) -> Result<Estimate, Error> {
    let n = times.len();
    if n == 0 || n != events.len() {
        return Err(Error::InvalidInput);
    }
    if n > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for t in times.iter().chain([tau]) {
        admit(ctx, &mut b, t)?;
        if t.numerator() < &Integer::zero() {
            return Err(Error::InvalidInput);
        }
    }
    let order = sorted(&mut b, times)?;
    if !le(&mut b, tau, &times[order[n - 1]])? {
        return Err(Error::InvalidInput);
    }
    let mut steps = Vec::new();
    let mut median = None;
    let half = b.quotient(&q(1), &q(2))?;
    let mut survival = q(1);
    let mut greenwood = q(0);
    let mut previous = q(0);
    let mut restricted_mean = q(0);
    let mut lost = q(0);
    let mut i = 0;
    while i < n {
        let time = &times[order[i]];
        let stop = if le(&mut b, time, tau)? { time } else { tau };
        let width = b.subtract_scalar(stop, &previous)?;
        let area = b.multiply_scalar(&width, &survival)?;
        restricted_mean = b.add_scalar(&restricted_mean, &area)?;
        previous = stop.clone();

        let at_risk = n - i;
        let mut deaths = 0;
        let start = i;
        while i < n && times[order[i]] == *time {
            deaths += usize::from(events[order[i]]);
            i += 1;
        }
        let remaining = at_risk - deaths;
        let hazard = b.quotient(&q(deaths), &q(at_risk))?;
        let mass = b.multiply_scalar(&survival, &hazard)?;
        lost = b.add_scalar(&lost, &mass)?;
        let factor = b.quotient(&q(remaining), &q(at_risk))?;
        survival = b.multiply_scalar(&survival, &factor)?;
        require(b.add_scalar(&lost, &survival)? == q(1))?;
        if median.is_none() && le(&mut b, &survival, &half)? {
            median = Some(time.clone());
        }
        let variance = if remaining == 0 {
            require(i == n && survival == q(0))?;
            None
        } else {
            let increment = b.quotient(&hazard, &q(remaining))?;
            greenwood = b.add_scalar(&greenwood, &increment)?;
            let sq = square(&mut b, &survival)?;
            Some(b.multiply_scalar(&sq, &greenwood)?)
        };
        steps.push(Step {
            time: time.clone(),
            at_risk,
            events: deaths,
            censored: i - start - deaths,
            survival: survival.clone(),
            variance,
        });
    }
    require(previous == *tau && le(&mut b, &restricted_mean, tau)?)?;
    Ok(Estimate {
        steps,
        median,
        restricted_mean,
    })
}

#[test]
fn censoring_at_jumps() {
    let ctx = EvaluationContext::default();
    let times = [q(3), q(1), q(1)];
    let flags = [true, false, true];
    let fit = kaplan_meier(&ctx, &times, &flags, &q(2)).unwrap();
    assert_eq!(fit.steps[0].variance, Some(frac(2, 27)));
    assert_eq!(fit.steps[1].variance, None);
    assert_eq!(fit.median, Some(q(3)));
    assert_eq!(fit.restricted_mean, frac(5, 3));
    let censored = kaplan_meier(&ctx, &times, &[false; 3], &q(3)).unwrap();
    assert_eq!(censored.median, None);
    assert_eq!(censored.restricted_mean, q(3));
    assert_eq!(
        kaplan_meier(&ctx, &times, &flags, &q(4)),
        Err(Error::InvalidInput)
    );
}
