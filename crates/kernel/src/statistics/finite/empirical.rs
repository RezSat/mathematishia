//! Exact finite joint laws and reproducible iid empirical resampling.
use super::*;
use crate::statistics::moments::Correlation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atom {
    pub value: Rational,
    pub mass: Rational,
}

fn aggregate(b: &mut WorkBudget, atoms: &[Atom]) -> Result<Vec<Atom>, Error> {
    if atoms.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    b.charge(atoms.len() as u64)?;
    let values: Vec<_> = atoms.iter().map(|a| a.value.clone()).collect();
    let order = sorted(b, &values)?;
    let mut out: Vec<Atom> = Vec::new();
    for i in order {
        let atom = &atoms[i];
        if atom.mass.numerator().is_zero() {
            continue;
        }
        if let Some(prior) = out.last_mut()
            && prior.value == atom.value
        {
            prior.mass = b.add_scalar(&prior.mass, &atom.mass)?;
        } else {
            out.push(atom.clone());
        }
    }
    Ok(out)
}

fn dot(b: &mut WorkBudget, a: &[Rational], p: &[Rational]) -> Result<Rational, Error> {
    let mut sum = q(0);
    for (x, y) in a.iter().zip(p) {
        let term = b.multiply_scalar(x, y)?;
        sum = b.add_scalar(&sum, &term)?;
    }
    Ok(sum)
}

fn variance(
    b: &mut WorkBudget,
    values: &[Rational],
    p: &[Rational],
    mean: &Rational,
) -> Result<Rational, Error> {
    let mut result = q(0);
    for (x, weight) in values.iter().zip(p) {
        let delta = b.subtract_scalar(x, mean)?;
        let square = square(b, &delta)?;
        let term = b.multiply_scalar(weight, &square)?;
        result = b.add_scalar(&result, &term)?;
    }
    Ok(result)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joint {
    x: Vec<Rational>,
    y: Vec<Rational>,
    masses: Vec<Vec<Rational>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointSummary {
    pub x_marginal: Vec<Rational>,
    pub y_marginal: Vec<Rational>,
    /// Column-conditional laws of X given Y; None for zero-mass columns.
    pub conditional_x: Vec<Option<Vec<Rational>>>,
    pub independent: bool,
    pub x_mean: Rational,
    pub y_mean: Rational,
    pub x_variance: Rational,
    pub y_variance: Rational,
    pub covariance: Rational,
    pub correlation: Option<Correlation>,
    pub sum_distribution: Vec<Atom>,
}

fn admit_joint(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    x: &[Rational],
    y: &[Rational],
    masses: &[Vec<Rational>],
) -> Result<(), Error> {
    if x.is_empty() || y.is_empty() || masses.len() != x.len() {
        return Err(Error::InvalidInput);
    }
    if x.len() > 64 || y.len() > 64 {
        return Err(Error::UnsupportedSize);
    }
    for support in [x, y] {
        for value in support {
            admit(ctx, b, value)?;
        }
        for w in support.windows(2) {
            if le(b, &w[1], &w[0])? {
                return Err(Error::InvalidInput);
            }
        }
    }
    let mut total = q(0);
    for row in masses {
        if row.len() != y.len() {
            return Err(Error::InvalidInput);
        }
        for p in row {
            probability(ctx, b, p)?;
            total = b.add_scalar(&total, p)?;
        }
    }
    if total != q(1) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

impl Joint {
    pub fn new(
        ctx: &EvaluationContext,
        x: &[Rational],
        y: &[Rational],
        masses: &[Vec<Rational>],
    ) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        admit_joint(ctx, &mut b, x, y, masses)?;
        Ok(Self {
            x: x.to_vec(),
            y: y.to_vec(),
            masses: masses.to_vec(),
        })
    }

    pub fn analyze(&self, ctx: &EvaluationContext) -> Result<JointSummary, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        admit_joint(ctx, &mut b, &self.x, &self.y, &self.masses)?;
        let mut xm = vec![q(0); self.x.len()];
        let mut ym = vec![q(0); self.y.len()];
        let mut atoms = Vec::new();
        let mut raw = q(0);
        for (i, row) in self.masses.iter().enumerate() {
            for (j, p) in row.iter().enumerate() {
                xm[i] = b.add_scalar(&xm[i], p)?;
                ym[j] = b.add_scalar(&ym[j], p)?;
                let product = b.multiply_scalar(&self.x[i], &self.y[j])?;
                let weighted = b.multiply_scalar(p, &product)?;
                raw = b.add_scalar(&raw, &weighted)?;
                if !p.numerator().is_zero() {
                    atoms.push(Atom {
                        value: b.add_scalar(&self.x[i], &self.y[j])?,
                        mass: p.clone(),
                    });
                }
            }
        }
        let ex = dot(&mut b, &self.x, &xm)?;
        let ey = dot(&mut b, &self.y, &ym)?;
        let vx = variance(&mut b, &self.x, &xm, &ex)?;
        let vy = variance(&mut b, &self.y, &ym, &ey)?;
        let shift = b.multiply_scalar(&ex, &ey)?;
        let cov = b.subtract_scalar(&raw, &shift)?;
        let radicand = b.multiply_scalar(&vx, &vy)?;
        let correlation = (!radicand.numerator().is_zero()).then(|| Correlation {
            numerator: cov.clone(),
            radicand,
        });
        let mut independent = true;
        let mut conditional_x = Vec::new();
        for (j, mass) in ym.iter().enumerate() {
            let mut column = Vec::new();
            for (i, row) in self.masses.iter().enumerate() {
                let product = b.multiply_scalar(&xm[i], mass)?;
                independent &= product == row[j];
                if !mass.numerator().is_zero() {
                    column.push(b.quotient(&row[j], mass)?);
                }
            }
            conditional_x.push((!mass.numerator().is_zero()).then_some(column));
        }
        let answer = JointSummary {
            x_marginal: xm,
            y_marginal: ym,
            conditional_x,
            independent,
            x_mean: ex,
            y_mean: ey,
            x_variance: vx,
            y_variance: vy,
            covariance: cov,
            correlation,
            sum_distribution: aggregate(&mut b, &atoms)?,
        };
        self.check(ctx, &mut b, &answer)?;
        Ok(answer)
    }

    fn check(
        &self,
        ctx: &EvaluationContext,
        b: &mut WorkBudget,
        a: &JointSummary,
    ) -> Result<(), Error> {
        require(a.x_marginal.len() == self.x.len())?;
        require(a.y_marginal.len() == self.y.len())?;
        require(a.conditional_x.len() == self.y.len())?;
        require(a.sum_distribution.len() <= self.x.len() * self.y.len())?;
        for p in a.x_marginal.iter().chain(&a.y_marginal) {
            probability(ctx, b, p)?;
        }
        for v in [
            &a.x_mean,
            &a.y_mean,
            &a.x_variance,
            &a.y_variance,
            &a.covariance,
        ] {
            admit(ctx, b, v)?;
        }
        for atom in &a.sum_distribution {
            admit(ctx, b, &atom.value)?;
            probability(ctx, b, &atom.mass)?;
            require(!atom.mass.numerator().is_zero())?;
        }
        for w in a.sum_distribution.windows(2) {
            require(!le(b, &w[1].value, &w[0].value)?)?;
        }
        let mut centered = q(0);
        let mut expected_atoms = vec![q(0); a.sum_distribution.len()];
        let mut independent = true;
        for (i, row) in self.masses.iter().enumerate() {
            let mut marginal = q(0);
            for (j, p) in row.iter().enumerate() {
                marginal = b.add_scalar(&marginal, p)?;
                independent &= b.multiply_scalar(&a.x_marginal[i], &a.y_marginal[j])? == *p;
                if p.numerator().is_zero() {
                    continue;
                }
                let dx = b.subtract_scalar(&self.x[i], &a.x_mean)?;
                let dy = b.subtract_scalar(&self.y[j], &a.y_mean)?;
                let product = b.multiply_scalar(&dx, &dy)?;
                let weighted = b.multiply_scalar(p, &product)?;
                centered = b.add_scalar(&centered, &weighted)?;
                let value = b.add_scalar(&self.x[i], &self.y[j])?;
                let (mut l, mut r) = (0, a.sum_distribution.len());
                while l < r {
                    let mid = l + (r - l) / 2;
                    if le(b, &value, &a.sum_distribution[mid].value)? {
                        r = mid;
                    } else {
                        l = mid + 1;
                    }
                }
                require(a.sum_distribution.get(l).is_some_and(|v| v.value == value))?;
                expected_atoms[l] = b.add_scalar(&expected_atoms[l], p)?;
            }
            require(marginal == a.x_marginal[i])?;
        }
        require(independent == a.independent && centered == a.covariance)?;
        for (p, atom) in expected_atoms.iter().zip(&a.sum_distribution) {
            require(p == &atom.mass)?;
        }
        let mut total_expectation = q(0);
        for (j, mass) in a.y_marginal.iter().enumerate() {
            let mut actual = q(0);
            for row in &self.masses {
                actual = b.add_scalar(&actual, &row[j])?;
            }
            require(actual == *mass)?;
            if mass.numerator().is_zero() {
                require(a.conditional_x[j].is_none())?;
                continue;
            }
            let column = a.conditional_x[j]
                .as_ref()
                .ok_or(Error::InvalidCertificate)?;
            require(column.len() == self.x.len())?;
            let mut sum = q(0);
            for (p, row) in column.iter().zip(&self.masses) {
                probability(ctx, b, p)?;
                require(b.multiply_scalar(p, mass)? == row[j])?;
                sum = b.add_scalar(&sum, p)?;
            }
            require(sum == q(1))?;
            let ex = dot(b, &self.x, column)?;
            let term = b.multiply_scalar(&ex, mass)?;
            total_expectation = b.add_scalar(&total_expectation, &term)?;
        }
        require(total_expectation == a.x_mean)?;
        require(dot(b, &self.x, &a.x_marginal)? == a.x_mean)?;
        require(dot(b, &self.y, &a.y_marginal)? == a.y_mean)?;
        require(variance(b, &self.x, &a.x_marginal, &a.x_mean)? == a.x_variance)?;
        require(variance(b, &self.y, &a.y_marginal, &a.y_mean)? == a.y_variance)?;
        let radicand = b.multiply_scalar(&a.x_variance, &a.y_variance)?;
        let cov_sq = square(b, &a.covariance)?;
        require(le(b, &cov_sq, &radicand)?)?;
        if let Some(c) = &a.correlation {
            admit(ctx, b, &c.numerator)?;
            admit(ctx, b, &c.radicand)?;
            require(
                !radicand.numerator().is_zero()
                    && c.radicand == radicand
                    && c.numerator == a.covariance,
            )
        } else {
            require(radicand.numerator().is_zero())
        }
    }

    pub fn verify(&self, ctx: &EvaluationContext, answer: &JointSummary) -> Result<(), Error> {
        let mut b = WorkBudget::new(ctx.limits());
        admit_joint(ctx, &mut b, &self.x, &self.y, &self.masses)?;
        self.check(ctx, &mut b, answer)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Statistic {
    Mean,
    Median,
}

/// SplitMix64-v1; ordered iid draws from the empirical distribution.
/// Deterministic reproducibility, not cryptographic randomness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResamplingPlan {
    pub seed: u64,
    pub replicates: usize,
    pub statistic: Statistic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bootstrap {
    pub plan: ResamplingPlan,
    pub sample_size: usize,
    pub values: Vec<Rational>,
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn index(b: &mut WorkBudget, state: &mut u64, n: usize) -> Result<usize, Error> {
    let n = n as u64;
    let threshold = n.wrapping_neg() % n;
    for _ in 0..64 {
        b.charge(1)?;
        let r = splitmix(state);
        if r >= threshold {
            return Ok((r % n) as usize);
        }
    }
    Err(Error::UnsupportedSize)
}

fn sample_statistic(
    b: &mut WorkBudget,
    sample: &[Rational],
    statistic: Statistic,
) -> Result<Rational, Error> {
    match statistic {
        Statistic::Mean => {
            let mut sum = q(0);
            for value in sample {
                sum = b.add_scalar(&sum, value)?;
            }
            Ok(b.quotient(&sum, &q(sample.len()))?)
        }
        Statistic::Median => {
            let order = sorted(b, sample)?;
            let mid = order.len() / 2;
            if order.len().is_multiple_of(2) {
                let sum = b.add_scalar(&sample[order[mid - 1]], &sample[order[mid]])?;
                Ok(b.quotient(&sum, &q(2))?)
            } else {
                Ok(sample[order[mid]].clone())
            }
        }
    }
}

fn admit_plan(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    data: &[Rational],
    plan: ResamplingPlan,
) -> Result<(), Error> {
    if data.is_empty() || plan.replicates == 0 {
        return Err(Error::InvalidInput);
    }
    if data.len() > 256 || plan.replicates > 4096 || data.len() * plan.replicates > 1_000_000 {
        return Err(Error::UnsupportedSize);
    }
    for x in data {
        admit(ctx, b, x)?;
    }
    Ok(())
}

fn draw(
    b: &mut WorkBudget,
    data: &[Rational],
    state: &mut u64,
    statistic: Statistic,
) -> Result<Rational, Error> {
    let mut sample = Vec::with_capacity(data.len());
    for _ in data {
        sample.push(data[index(b, state, data.len())?].clone());
    }
    sample_statistic(b, &sample, statistic)
}

/// Replicate statistics, not an exact population confidence interval.
pub fn bootstrap(
    ctx: &EvaluationContext,
    data: &[Rational],
    plan: ResamplingPlan,
) -> Result<Bootstrap, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit_plan(ctx, &mut b, data, plan)?;
    let mut state = plan.seed;
    let mut values = Vec::with_capacity(plan.replicates);
    for _ in 0..plan.replicates {
        values.push(draw(&mut b, data, &mut state, plan.statistic)?);
    }
    let result = Bootstrap {
        plan,
        sample_size: data.len(),
        values,
    };
    check_bootstrap(ctx, &mut b, data, plan, &result)?;
    Ok(result)
}

fn check_bootstrap(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    data: &[Rational],
    plan: ResamplingPlan,
    result: &Bootstrap,
) -> Result<(), Error> {
    require(result.plan == plan && result.sample_size == data.len())?;
    require(result.values.len() == plan.replicates)?;
    let mut state = plan.seed;
    for value in &result.values {
        admit(ctx, b, value)?;
        require(*value == draw(b, data, &mut state, plan.statistic)?)?;
    }
    Ok(())
}

pub fn verify_bootstrap(
    ctx: &EvaluationContext,
    data: &[Rational],
    plan: ResamplingPlan,
    result: &Bootstrap,
) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit_plan(ctx, &mut b, data, plan)?;
    check_bootstrap(ctx, &mut b, data, plan, result)
}

/// Exhaustive ordered bootstrap mean law, separate from sampled replicates.
pub fn exact_bootstrap_mean(
    ctx: &EvaluationContext,
    data: &[Rational],
) -> Result<Vec<Atom>, Error> {
    let n = data.len();
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    if n > 5 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for x in data {
        admit(ctx, &mut b, x)?;
    }
    let count = n.pow(n as u32);
    let mass = b.quotient(&q(1), &q(count))?;
    let mut atoms = Vec::with_capacity(count);
    for mut code in 0..count {
        let mut sum = q(0);
        for _ in 0..n {
            sum = b.add_scalar(&sum, &data[code % n])?;
            code /= n;
        }
        atoms.push(Atom {
            value: b.quotient(&sum, &q(n))?,
            mass: mass.clone(),
        });
    }
    let result = aggregate(&mut b, &atoms)?;
    let empirical = vec![b.quotient(&q(1), &q(n))?; n];
    let mean = dot(&mut b, data, &empirical)?;
    let var = variance(&mut b, data, &empirical, &mean)?;
    let expected_var = b.quotient(&var, &q(n))?;
    let values: Vec<_> = result.iter().map(|x| x.value.clone()).collect();
    let masses: Vec<_> = result.iter().map(|x| x.mass.clone()).collect();
    require(dot(&mut b, &values, &masses)? == mean)?;
    require(variance(&mut b, &values, &masses, &mean)? == expected_var)?;
    require(dot(&mut b, &vec![q(1); masses.len()], &masses)? == q(1))?;
    Ok(result)
}

#[test]
fn dependent_uncorrelated_and_zero_conditioning() {
    let c = EvaluationContext::default();
    let x = [frac(-1, 1), q(0), q(1)];
    let y = [q(0), q(1), q(2)];
    let t = frac(1, 3);
    let rows = [
        vec![q(0), t.clone(), q(0)],
        vec![t.clone(), q(0), q(0)],
        vec![q(0), t, q(0)],
    ];
    let joint = Joint::new(&c, &x, &y, &rows).unwrap();
    let mut result = joint.analyze(&c).unwrap();
    assert!(!result.independent);
    assert_eq!(result.covariance, q(0));
    assert!(result.conditional_x[2].is_none());
    assert_eq!(result.sum_distribution[0].value, q(0));
    assert_eq!(result.sum_distribution[0].mass, frac(2, 3));
    joint.verify(&c, &result).unwrap();
    result.independent = true;
    assert!(joint.verify(&c, &result).is_err());
}

#[test]
fn exact_and_sampled_bootstrap_are_distinct() {
    let c = EvaluationContext::default();
    let data = [q(0), q(2)];
    let exact = exact_bootstrap_mean(&c, &data).unwrap();
    assert_eq!(exact.len(), 3);
    assert_eq!(exact[0].mass, frac(1, 4));
    assert_eq!(exact[1].mass, frac(1, 2));
    assert_eq!(exact[2].mass, frac(1, 4));
    assert_eq!(splitmix(&mut 0), 0xe220a8397b1dcdaf);
    let plan = ResamplingPlan {
        seed: 42,
        replicates: 16,
        statistic: Statistic::Mean,
    };
    let mut a = bootstrap(&c, &data, plan).unwrap();
    assert_eq!(a, bootstrap(&c, &data, plan).unwrap());
    let constant = bootstrap(&c, &[q(7), q(7)], plan).unwrap();
    assert_eq!(constant.values, vec![q(7); 16]);
    a.values[0] = q(3);
    assert!(verify_bootstrap(&c, &data, plan, &a).is_err());
}
