//! Exact orthogonal Krylov projection and rational Ritz residuals.
//! An unresolved projected spectrum never implies a complete ambient spectrum.
use super::*;
use crate::RationalPolynomial;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    /// Unnormalized orthogonal basis, stored as a list of vectors.
    pub basis: Rows,
    pub gram_diagonal: Vec<Rational>,
    pub projected: Rows,
    pub invariant_space: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub value: Rational,
    pub vector: Vec<Rational>,
    /// Squared distance to some eigenvalue is at most this quantity.
    pub residual_bound_squared: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ritz {
    pub projection: Projection,
    pub characteristic: RationalPolynomial,
    pub pairs: Vec<Pair>,
    pub complete_projected: bool,
}

fn project(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    a: &Sparse,
    start: &[Rational],
    limit: usize,
) -> Result<Projection, Error> {
    if a.rows > 512 || limit > 8 || limit > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    a.validate(ctx, b)?;
    if a.rows != a.cols || start.len() != a.rows || limit == 0 || a.transposed(b)? != *a {
        return Err(Error::InvalidInput);
    }
    admit(ctx, b, start)?;
    if start.iter().all(|x| *x == q(0)) {
        return Err(Error::InvalidInput);
    }
    let mut basis: Rows = Vec::new();
    let mut gram_diagonal = Vec::new();
    let mut v = start.to_vec();
    let mut images = Vec::new();
    let mut invariant_space = false;
    for _ in 0..limit.min(a.rows) {
        let norm = dot(b, &v, v.iter())?;
        require(norm.numerator() > &Integer::zero())?;
        let av = a.apply(b, &v)?;
        basis.push(v);
        gram_diagonal.push(norm);
        images.push(av.clone());
        v = av;
        for (u, norm) in basis.iter().zip(&gram_diagonal) {
            let inner = dot(b, &v, u.iter())?;
            let scale = b.quotient(&inner, norm)?;
            factors::scaled_add(b, &mut v, &(-scale), u)?;
        }
        for u in &basis {
            require(dot(b, &v, u.iter())? == q(0))?;
        }
        if v.iter().all(|x| *x == q(0)) {
            invariant_space = true;
            break;
        }
    }
    let mut projected = Vec::new();
    for u in &basis {
        let row = images
            .iter()
            .map(|v| dot(b, u, v.iter()))
            .collect::<Result<Vec<_>, _>>()?;
        projected.push(row);
    }
    for (i, row) in projected.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            require(*x == projected[j][i])?;
        }
    }
    Ok(Projection {
        basis,
        gram_diagonal,
        projected,
        invariant_space,
    })
}

fn normalized_operator(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    p: &Projection,
) -> Result<ExactMatrix, Error> {
    let mut operator = p.projected.clone();
    for (row, norm) in operator.iter_mut().zip(&p.gram_diagonal) {
        for x in row {
            *x = b.quotient(x, norm)?;
        }
    }
    ExactMatrix::new(ctx, operator).map_err(|_| Error::InvalidInput)
}

fn lift(
    b: &mut WorkBudget,
    a: &Sparse,
    p: &Projection,
    value: &Rational,
    coordinates: &[Rational],
) -> Result<Pair, Error> {
    let mut vector = vec![q(0); a.rows];
    for (u, c) in p.basis.iter().zip(coordinates) {
        factors::scaled_add(b, &mut vector, c, u)?;
    }
    let norm = dot(b, &vector, vector.iter())?;
    require(norm.numerator() > &Integer::zero())?;
    let mut residual = a.apply(b, &vector)?;
    factors::scaled_add(b, &mut residual, &(-value), &vector)?;
    for u in &p.basis {
        require(dot(b, &residual, u.iter())? == q(0))?;
    }
    let rr = dot(b, &residual, residual.iter())?;
    let bound = b.quotient(&rr, &norm)?;
    Ok(Pair {
        value: value.clone(),
        vector,
        residual_bound_squared: bound,
    })
}

pub fn ritz(
    ctx: &EvaluationContext,
    a: &Sparse,
    start: &[Rational],
    limit: usize,
) -> Result<Ritz, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    compute(ctx, &mut b, a, start, limit)
}

fn compute(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    a: &Sparse,
    start: &[Rational],
    limit: usize,
) -> Result<Ritz, Error> {
    let projection = project(ctx, b, a, start, limit)?;
    let operator = normalized_operator(ctx, b, &projection)?;
    let s = spectrum::rational_spectrum_checked(b, &operator)?;
    let complete_projected = matches!(
        s.diagonalization,
        spectrum::Diagonalization::Complete { .. }
    );
    let mut pairs = Vec::new();
    for space in s.spaces {
        for v in space.rank.kernel {
            pairs.push(lift(b, a, &projection, &space.eigenvalue, &v)?);
        }
    }
    Ok(Ritz {
        projection,
        characteristic: s.characteristic,
        pairs,
        complete_projected,
    })
}

/// Reconstruct the admitted Krylov space and verify the projected spectral
/// certificate and exact lifted residuals using one cumulative work meter.
pub fn verify(
    ctx: &EvaluationContext,
    a: &Sparse,
    start: &[Rational],
    limit: usize,
    proof: &Ritz,
) -> Result<(), Error> {
    require(proof.projection.basis.len() <= 8 && proof.pairs.len() <= 8)?;
    let mut b = WorkBudget::new(ctx.limits());
    require(compute(ctx, &mut b, a, start, limit)? == *proof)
}

#[test]
fn rational_ritz_and_residual() {
    let c = EvaluationContext::default();
    let a = Sparse::from_triplets(&c, 2, 2, &[(0, 0, q(1)), (1, 1, q(3))]).unwrap();
    let short = ritz(&c, &a, &[q(1), q(1)], 1).unwrap();
    assert_eq!(short.pairs[0].value, q(2));
    assert_eq!(short.pairs[0].residual_bound_squared, q(1));
    assert!(!short.projection.invariant_space);
    let mut full = ritz(&c, &a, &[q(1), q(1)], 2).unwrap();
    assert!(full.complete_projected && full.projection.invariant_space);
    assert_eq!(full.pairs.len(), 2);
    assert!(full.pairs.iter().all(|p| p.residual_bound_squared == q(0)));
    full.pairs[0].residual_bound_squared = q(2);
    assert!(verify(&c, &a, &[q(1), q(1)], 2, &full).is_err());
    let one = ritz(&c, &a, &[q(1), q(0)], 2).unwrap();
    assert_eq!(one.projection.basis.len(), 1);
    assert!(one.projection.invariant_space);
}
