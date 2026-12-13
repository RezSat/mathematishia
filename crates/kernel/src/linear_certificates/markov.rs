//! Exact finite row-stochastic Markov chains. Stationarity is not convergence.
use super::*;

fn distribution(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    v: &[Rational],
    n: usize,
) -> Result<(), Error> {
    if v.len() != n {
        return Err(Error::InvalidInput);
    }
    admit(ctx, b, v)?;
    let mut sum = q(0);
    for x in v {
        if x.numerator() < &Integer::zero() {
            return Err(Error::InvalidInput);
        }
        sum = b.add_scalar(&sum, x)?;
    }
    if sum != q(1) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn chain(ctx: &EvaluationContext, b: &mut WorkBudget, p: &Rows) -> Result<(), Error> {
    if p.is_empty() {
        return Err(Error::InvalidInput);
    }
    if p.len() > 16 {
        return Err(Error::UnsupportedSize);
    }
    for row in p {
        distribution(ctx, b, row, p.len())?;
    }
    Ok(())
}

fn row_product(b: &mut WorkBudget, x: &[Rational], a: &Rows) -> Result<Vec<Rational>, Error> {
    (0..a[0].len())
        .map(|j| dot(b, x, a.iter().map(|r| &r[j])))
        .collect()
}

fn product(b: &mut WorkBudget, a: &Rows, c: &Rows) -> Result<Rows, Error> {
    a.iter().map(|row| row_product(b, row, c)).collect()
}

fn identity(n: usize) -> Rows {
    (0..n)
        .map(|i| (0..n).map(|j| q(usize::from(i == j))).collect())
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    pub distribution: Vec<Rational>,
    /// Successive powers P^(2^i), including P itself if steps > 0.
    pub powers: Vec<Rows>,
}

fn bits(steps: u64) -> Result<usize, Error> {
    if steps > 1_000_000 {
        return Err(Error::UnsupportedSize);
    }
    Ok((u64::BITS - steps.leading_zeros()) as usize)
}

fn check_transition(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    p: &Rows,
    initial: &[Rational],
    steps: u64,
    proof: &Transition,
) -> Result<(), Error> {
    let count = bits(steps)?;
    require(proof.powers.len() == count)?;
    distribution(ctx, b, &proof.distribution, p.len())?;
    let mut current = initial.to_vec();
    for (i, power) in proof.powers.iter().enumerate() {
        require(power.len() == p.len())?;
        chain(ctx, b, power)?;
        if i == 0 {
            require(power == p)?;
        } else {
            let prev = &proof.powers[i - 1];
            require(product(b, prev, prev)? == *power)?;
        }
        if steps & (1 << i) != 0 {
            current = row_product(b, &current, power)?;
        }
    }
    require(current == proof.distribution)
}

pub fn transition(
    ctx: &EvaluationContext,
    p: &Rows,
    initial: &[Rational],
    steps: u64,
) -> Result<Transition, Error> {
    let count = bits(steps)?;
    let mut b = WorkBudget::new(ctx.limits());
    chain(ctx, &mut b, p)?;
    distribution(ctx, &mut b, initial, p.len())?;
    let mut powers = Vec::with_capacity(count);
    let mut current = initial.to_vec();
    for i in 0..count {
        let next = if i == 0 {
            p.clone()
        } else {
            product(&mut b, &powers[i - 1], &powers[i - 1])?
        };
        if steps & (1 << i) != 0 {
            current = row_product(&mut b, &current, &next)?;
        }
        powers.push(next);
    }
    let proof = Transition {
        distribution: current,
        powers,
    };
    check_transition(ctx, &mut b, p, initial, steps, &proof)?;
    Ok(proof)
}

pub fn verify_transition(
    ctx: &EvaluationContext,
    p: &Rows,
    initial: &[Rational],
    steps: u64,
    proof: &Transition,
) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    chain(ctx, &mut b, p)?;
    distribution(ctx, &mut b, initial, p.len())?;
    check_transition(ctx, &mut b, p, initial, steps, proof)
}

fn stationary_system(b: &mut WorkBudget, p: &Rows) -> Result<(Rows, Vec<Rational>), Error> {
    let n = p.len();
    let mut a = identity(n);
    for (i, row) in a.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = b.subtract_scalar(&p[j][i], x)?;
        }
    }
    a.push(vec![q(1); n]);
    let mut rhs = vec![q(0); n];
    rhs.push(q(1));
    Ok((a, rhs))
}

/// The stationary distributions are precisely the solutions of this
/// certified affine system that also satisfy every coordinate >= 0.
/// A unique solution is itself checked as a probability distribution.
/// An infinite affine solution is NOT a claim that every parameter is valid.
pub fn stationary(ctx: &EvaluationContext, p: &Rows) -> Result<System, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    chain(ctx, &mut b, p)?;
    let (a, rhs) = stationary_system(&mut b, p)?;
    let proof = solve_rows(&mut b, &a, &rhs)?;
    check_stationary_solution(ctx, &mut b, p.len(), &proof)?;
    Ok(proof)
}

fn check_stationary_solution(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    n: usize,
    proof: &System,
) -> Result<(), Error> {
    match &proof.solution {
        LinearSystemSolution::Unique(x) => distribution(ctx, b, x, n),
        LinearSystemSolution::Infinite { .. } => Ok(()),
        LinearSystemSolution::Inconsistent => Err(Error::InvalidCertificate),
    }
}

pub fn verify_stationary(ctx: &EvaluationContext, p: &Rows, proof: &System) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    chain(ctx, &mut b, p)?;
    let (a, rhs) = stationary_system(&mut b, p)?;
    validate(&mut b, &a, &rhs, proof)?;
    check_stationary_solution(ctx, &mut b, p.len(), proof)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Absorption {
    pub transient: Vec<usize>,
    pub absorbing: Vec<usize>,
    /// (I-Q)^-1 in transient-state order.
    pub fundamental: Rows,
    /// Rows indexed by transient states; columns indexed by absorbing states.
    pub probabilities: Rows,
    pub expected_steps: Vec<Rational>,
}

struct Partition {
    transient: Vec<usize>,
    absorbing: Vec<usize>,
    a: Rows,
    r: Rows,
}

fn partition(b: &mut WorkBudget, p: &Rows) -> Result<Partition, Error> {
    let (absorbing, transient): (Vec<_>, Vec<_>) = (0..p.len()).partition(|&i| p[i][i] == q(1));
    // Reverse reachability: each nonabsorbing state must reach an absorber
    // along positive edges. Finiteness then gives eventual absorption a.s.
    if absorbing.is_empty() {
        return Err(Error::InvalidInput);
    }
    let mut reachable = vec![false; p.len()];
    for &i in &absorbing {
        reachable[i] = true;
    }
    for _ in 0..p.len() {
        for (i, row) in p.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                if reachable[j] && *value != q(0) {
                    reachable[i] = true;
                }
            }
        }
    }
    if reachable.contains(&false) {
        return Err(Error::InvalidInput);
    }
    let mut a = identity(transient.len());
    for (i, &s) in transient.iter().enumerate() {
        for (j, &t) in transient.iter().enumerate() {
            a[i][j] = b.subtract_scalar(&a[i][j], &p[s][t])?;
        }
    }
    let r = select(p, &transient, &absorbing);
    Ok(Partition {
        transient,
        absorbing,
        a,
        r,
    })
}

fn check_absorption(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    part: &Partition,
    proof: &Absorption,
) -> Result<(), Error> {
    require(proof.transient == part.transient && proof.absorbing == part.absorbing)?;
    let n = part.transient.len();
    require(
        proof.fundamental.len() == n
            && proof.probabilities.len() == n
            && proof.expected_steps.len() == n,
    )?;
    if n == 0 {
        return Ok(());
    }
    for row in &proof.fundamental {
        require(row.len() == n)?;
        admit(ctx, b, row)?;
        require(row.iter().all(|x| x.numerator() >= &Integer::zero()))?;
    }
    require(product(b, &part.a, &proof.fundamental)? == identity(n))?;
    for row in &proof.probabilities {
        distribution(ctx, b, row, part.absorbing.len())?;
    }
    require(product(b, &proof.fundamental, &part.r)? == proof.probabilities)?;
    admit(ctx, b, &proof.expected_steps)?;
    require(apply(b, &proof.fundamental, &vec![q(1); n])? == proof.expected_steps)
}

/// Refuses chains with any nonabsorbing closed class. Already absorbing
/// states have zero time and unit probability at their own state.
pub fn absorption(ctx: &EvaluationContext, p: &Rows) -> Result<Absorption, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    chain(ctx, &mut b, p)?;
    let part = partition(&mut b, p)?;
    let n = part.transient.len();
    let mut fundamental = vec![vec![q(0); n]; n];
    for (j, rhs) in identity(n).iter().enumerate() {
        let s = solve_rows(&mut b, &part.a, rhs)?;
        let LinearSystemSolution::Unique(x) = s.solution else {
            return Err(Error::InvalidCertificate);
        };
        for (i, value) in x.into_iter().enumerate() {
            fundamental[i][j] = value;
        }
    }
    let probabilities = if n == 0 {
        Vec::new()
    } else {
        product(&mut b, &fundamental, &part.r)?
    };
    let expected_steps = apply(&mut b, &fundamental, &vec![q(1); n])?;
    let proof = Absorption {
        transient: part.transient.clone(),
        absorbing: part.absorbing.clone(),
        fundamental,
        probabilities,
        expected_steps,
    };
    check_absorption(ctx, &mut b, &part, &proof)?;
    Ok(proof)
}

pub fn verify_absorption(
    ctx: &EvaluationContext,
    p: &Rows,
    proof: &Absorption,
) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    chain(ctx, &mut b, p)?;
    let part = partition(&mut b, p)?;
    check_absorption(ctx, &mut b, &part, proof)
}

#[test]
fn exact_transition_stationary_and_absorption() {
    let c = EvaluationContext::default();
    let half = Rational::new(1.into(), 2.into()).unwrap();
    let quarter = Rational::new(1.into(), 4.into()).unwrap();
    let three_quarters = Rational::new(3.into(), 4.into()).unwrap();
    let p = vec![vec![half.clone(), half], vec![q(0), q(1)]];
    let initial = [q(1), q(0)];
    let mut t = transition(&c, &p, &initial, 2).unwrap();
    assert_eq!(t.distribution, [quarter, three_quarters]);
    assert_eq!(
        transition(&c, &p, &initial, 0).unwrap().distribution,
        initial
    );
    t.powers[1][0].reverse();
    assert!(verify_transition(&c, &p, &initial, 2, &t).is_err());
    let s = stationary(&c, &p).unwrap();
    assert_eq!(s.solution, LinearSystemSolution::Unique(vec![q(0), q(1)]));
    verify_stationary(&c, &p, &s).unwrap();
    let mut a = absorption(&c, &p).unwrap();
    assert_eq!(a.expected_steps, [q(2)]);
    assert_eq!(a.probabilities, vec![vec![q(1)]]);
    a.expected_steps[0] = q(1);
    assert!(verify_absorption(&c, &p, &a).is_err());
}

#[test]
fn periodic_reducible_and_invalid() {
    let c = EvaluationContext::default();
    let p = vec![vec![q(0), q(1)], vec![q(1), q(0)]];
    assert_eq!(
        transition(&c, &p, &[q(1), q(0)], 999_999)
            .unwrap()
            .distribution,
        [q(0), q(1)]
    );
    assert!(absorption(&c, &p).is_err());
    assert!(matches!(
        stationary(&c, &identity(2)).unwrap().solution,
        LinearSystemSolution::Infinite { .. }
    ));
    assert!(absorption(&c, &identity(2)).unwrap().transient.is_empty());
    let closed = vec![
        vec![q(0), q(1), q(0)],
        vec![q(1), q(0), q(0)],
        vec![q(0), q(0), q(1)],
    ];
    assert!(absorption(&c, &closed).is_err());
    assert!(stationary(&c, &vec![vec![q(2)]]).is_err());
    assert!(transition(&c, &p, &[q(1), q(0)], 1_000_001).is_err());
}
