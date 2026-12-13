//! Sample covariance and rational spectral PCA. Unresolved algebraic
//! spectra remain explicit; a repeated eigenspace has no canonical axes.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    pub eigenvalue: Rational,
    /// Loading = direction / sqrt(norm_squared).
    pub direction: Vec<Rational>,
    pub norm_squared: Rational,
    /// Each normalized score is this numerator / sqrt(norm_squared).
    pub score_numerators: Vec<Rational>,
    pub explained_ratio: Option<Rational>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Components {
    Complete(Vec<Component>),
    Unresolved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pca {
    pub mean: Vec<Rational>,
    pub covariance: Rows,
    pub characteristic: Poly,
    pub components: Components,
}

struct Centered {
    mean: Vec<Rational>,
    rows: Rows,
    covariance: Rows,
    trace: Rational,
}

fn center(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    observations: &Rows,
) -> Result<Centered, Error> {
    let n = observations.len();
    let p = observations.first().map_or(0, Vec::len);
    if n > 256 || p > 8 || p > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    if n < 2 || p == 0 || observations.iter().any(|row| row.len() != p) {
        return Err(Error::InvalidInput);
    }
    let mut mean = vec![q(0); p];
    for row in observations {
        admit(ctx, b, row)?;
        for (s, x) in mean.iter_mut().zip(row) {
            *s = b.add_scalar(s, x)?;
        }
    }
    for s in &mut mean {
        *s = b.quotient(s, &q(n))?;
    }
    let rows: Rows = observations
        .iter()
        .map(|row| {
            row.iter()
                .zip(&mean)
                .map(|(x, m)| Ok(b.subtract_scalar(x, m)?))
                .collect::<Result<_, Error>>()
        })
        .collect::<Result<_, Error>>()?;
    let mut covariance = vec![vec![q(0); p]; p];
    let mut trace = q(0);
    for (i, row) in covariance.iter_mut().enumerate() {
        let x: Vec<_> = rows.iter().map(|r| r[i].clone()).collect();
        for (j, slot) in row.iter_mut().enumerate() {
            let term = dot(b, &x, rows.iter().map(|r| &r[j]))?;
            *slot = b.quotient(&term, &q(n - 1))?;
        }
        trace = b.add_scalar(&trace, &row[i])?;
    }
    Ok(Centered {
        mean,
        rows,
        covariance,
        trace,
    })
}

fn component(
    b: &mut WorkBudget,
    d: &Centered,
    eigenvalue: Rational,
    mut v: Vec<Rational>,
    prior: &[Component],
) -> Result<Component, Error> {
    for c in prior {
        let inner = dot(b, &v, c.direction.iter())?;
        let scale = b.quotient(&inner, &c.norm_squared)?;
        for (x, y) in v.iter_mut().zip(&c.direction) {
            let term = b.multiply_scalar(&scale, y)?;
            *x = b.subtract_scalar(x, &term)?;
        }
    }
    if v.iter()
        .find(|x| **x != q(0))
        .is_some_and(|x| x.numerator() < &Integer::zero())
    {
        for x in &mut v {
            *x = -&*x;
        }
    }
    let norm_squared = dot(b, &v, v.iter())?;
    require(norm_squared.numerator() > &Integer::zero())?;
    let score_numerators = apply(b, &d.rows, &v)?;
    let explained_ratio = if d.trace == q(0) {
        None
    } else {
        Some(b.quotient(&eigenvalue, &d.trace)?)
    };
    Ok(Component {
        eigenvalue,
        direction: v,
        norm_squared,
        score_numerators,
        explained_ratio,
    })
}

fn check(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    d: &Centered,
    a: &ExactMatrix,
    proof: &Pca,
) -> Result<(), Error> {
    require(proof.mean == d.mean && proof.covariance == d.covariance)?;
    verify_poly(b, a, &proof.characteristic)?;
    let Components::Complete(components) = &proof.components else {
        return Ok(());
    };
    let p = d.mean.len();
    require(components.len() == p)?;
    let mut sum = q(0);
    for (i, c) in components.iter().enumerate() {
        require(c.direction.len() == p && c.score_numerators.len() == d.rows.len())?;
        admit(ctx, b, &c.direction)?;
        admit(ctx, b, &c.score_numerators)?;
        admit(ctx, b, &[c.eigenvalue.clone(), c.norm_squared.clone()])?;
        require(
            c.eigenvalue.numerator() >= &Integer::zero()
                && c.norm_squared.numerator() > &Integer::zero(),
        )?;
        if i > 0 {
            let difference = b.subtract_scalar(&components[i - 1].eigenvalue, &c.eigenvalue)?;
            require(difference.numerator() >= &Integer::zero())?;
        }
        require(dot(b, &c.direction, c.direction.iter())? == c.norm_squared)?;
        for other in &components[..i] {
            require(dot(b, &c.direction, other.direction.iter())? == q(0))?;
        }
        let image = apply(b, &d.covariance, &c.direction)?;
        for (x, y) in c.direction.iter().zip(image) {
            require(b.multiply_scalar(x, &c.eigenvalue)? == y)?;
        }
        require(apply(b, &d.rows, &c.direction)? == c.score_numerators)?;
        if d.trace == q(0) {
            require(c.explained_ratio.is_none())?;
        } else {
            let ratio = c
                .explained_ratio
                .as_ref()
                .ok_or(Error::InvalidCertificate)?;
            admit(ctx, b, std::slice::from_ref(ratio))?;
            require(b.multiply_scalar(ratio, &d.trace)? == c.eigenvalue)?;
        }
        sum = b.add_scalar(&sum, &c.eigenvalue)?;
    }
    require(sum == d.trace)
}

pub fn sample_pca(ctx: &EvaluationContext, observations: &Rows) -> Result<Pca, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let d = center(ctx, &mut b, observations)?;
    let a = ExactMatrix::new(ctx, d.covariance.clone()).map_err(|_| Error::InvalidInput)?;
    let spectrum = rational_spectrum_checked(&mut b, &a)?;
    let components = if matches!(spectrum.diagonalization, Diagonalization::Complete { .. }) {
        let mut ordered = Vec::new();
        for space in spectrum.spaces {
            let mut i = ordered.len();
            while i > 0 {
                let previous: &Eigenspace = &ordered[i - 1];
                let delta = b.subtract_scalar(&previous.eigenvalue, &space.eigenvalue)?;
                if delta.numerator() >= &Integer::zero() {
                    break;
                }
                i -= 1;
            }
            ordered.insert(i, space);
        }
        let mut result = Vec::new();
        for space in ordered {
            for v in space.rank.kernel {
                result.push(component(&mut b, &d, space.eigenvalue.clone(), v, &result)?);
            }
        }
        Components::Complete(result)
    } else {
        Components::Unresolved
    };
    let proof = Pca {
        mean: d.mean.clone(),
        covariance: d.covariance.clone(),
        characteristic: spectrum.characteristic,
        components,
    };
    check(ctx, &mut b, &d, &a, &proof)?;
    Ok(proof)
}

pub fn verify_pca(ctx: &EvaluationContext, observations: &Rows, proof: &Pca) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let d = center(ctx, &mut b, observations)?;
    let a = ExactMatrix::new(ctx, d.covariance.clone()).map_err(|_| Error::InvalidInput)?;
    check(ctx, &mut b, &d, &a, proof)
}

/// Project onto the explicitly selected leading basis vectors, then add
/// the mean. A cutoff inside a repeated eigenspace is basis-dependent.
pub fn reconstruct(
    ctx: &EvaluationContext,
    observations: &Rows,
    proof: &Pca,
    count: usize,
) -> Result<Rows, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let d = center(ctx, &mut b, observations)?;
    let a = ExactMatrix::new(ctx, d.covariance.clone()).map_err(|_| Error::InvalidInput)?;
    check(ctx, &mut b, &d, &a, proof)?;
    let Components::Complete(components) = &proof.components else {
        return Err(Error::InvalidInput);
    };
    if count > components.len() {
        return Err(Error::InvalidInput);
    }
    let mut rows = vec![d.mean; observations.len()];
    for c in &components[..count] {
        for (row, score) in rows.iter_mut().zip(&c.score_numerators) {
            let scale = b.quotient(score, &c.norm_squared)?;
            for (x, v) in row.iter_mut().zip(&c.direction) {
                let term = b.multiply_scalar(&scale, v)?;
                *x = b.add_scalar(x, &term)?;
            }
        }
    }
    Ok(rows)
}

#[test]
fn rank_one_pca_and_constant_data() {
    let c = EvaluationContext::default();
    let observations = vec![vec![-q(1), -q(1)], vec![q(1), q(1)]];
    let mut proof = sample_pca(&c, &observations).unwrap();
    assert_eq!(proof.covariance, vec![vec![q(2), q(2)]; 2]);
    assert_eq!(
        reconstruct(&c, &observations, &proof, 1).unwrap(),
        observations
    );
    let Components::Complete(ref mut components) = proof.components else {
        panic!("rational rank-one spectrum");
    };
    assert_eq!(components[0].eigenvalue, q(4));
    assert_eq!(components[0].explained_ratio, Some(q(1)));
    components[0].score_numerators[0] = q(999);
    assert!(verify_pca(&c, &observations, &proof).is_err());
    let constant = vec![vec![q(3), q(7)]; 2];
    let zero = sample_pca(&c, &constant).unwrap();
    let Components::Complete(components) = zero.components else {
        panic!("zero spectrum");
    };
    assert!(components.iter().all(|c| c.explained_ratio.is_none()));
}
