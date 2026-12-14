//! Rational witnesses for QR and positive-definite Cholesky factors.
use super::*;

pub mod functions;
pub mod models;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orthogonal {
    /// Nonzero orthogonal columns u_i, normalized symbolically by sqrt(norms[i]).
    pub columns: Rows,
    pub norms: Vec<Rational>,
    pub accepted: Vec<usize>,
    /// Each input column j is sum_i coordinates[j][i] u_i.
    /// R_ij = coordinates[j][i] sqrt(norms[i]).
    pub coordinates: Rows,
}

pub(super) fn scaled_add(
    b: &mut WorkBudget,
    x: &mut [Rational],
    scale: &Rational,
    y: &[Rational],
) -> Result<(), Error> {
    for (u, v) in x.iter_mut().zip(y) {
        let term = b.multiply_scalar(scale, v)?;
        *u = b.add_scalar(u, &term)?;
    }
    Ok(())
}

pub fn gram_schmidt(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Orthogonal, Error> {
    let mut b = input(ctx, a)?;
    let mut result = Orthogonal {
        columns: Vec::new(),
        norms: Vec::new(),
        accepted: Vec::new(),
        coordinates: Vec::new(),
    };
    for j in 0..a.column_count() {
        let v: Vec<_> = a.rows().iter().map(|row| row[j].clone()).collect();
        let mut w = v.clone();
        let mut coeff = Vec::new();
        for (u, norm) in result.columns.iter().zip(&result.norms) {
            let inner = dot(&mut b, u, v.iter())?;
            let c = b.quotient(&inner, norm)?;
            scaled_add(&mut b, &mut w, &(-&c), u)?;
            coeff.push(c);
        }
        let norm = dot(&mut b, &w, w.iter())?;
        if norm != q(0) {
            result.accepted.push(j);
            result.columns.push(w);
            result.norms.push(norm);
            coeff.push(q(1));
        }
        result.coordinates.push(coeff);
    }
    for c in &mut result.coordinates {
        c.resize(result.columns.len(), q(0));
    }
    check_orthogonal(&mut b, a, &result)?;
    Ok(result)
}

pub fn verify_orthogonal(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    r: &Orthogonal,
) -> Result<(), Error> {
    check_orthogonal(&mut input(ctx, a)?, a, r)
}

fn check_orthogonal(b: &mut WorkBudget, a: &ExactMatrix, r: &Orthogonal) -> Result<(), Error> {
    let (m, n) = (a.row_count(), a.column_count());
    let k = r.columns.len();
    require(k <= m.min(n) && r.norms.len() == k && r.accepted.len() == k)?;
    require(r.coordinates.len() == n && r.coordinates.iter().all(|row| row.len() == k))?;
    require(r.accepted.windows(2).all(|pair| pair[0] < pair[1]))?;
    for (i, u) in r.columns.iter().enumerate() {
        require(u.len() == m && r.accepted[i] < n)?;
        require(r.norms[i] != q(0) && dot(b, u, u.iter())? == r.norms[i])?;
        for v in &r.columns[..i] {
            require(dot(b, u, v.iter())? == q(0))?;
        }
        // Unit pivots give the reverse span inclusion by induction.
        require(r.coordinates[r.accepted[i]][i] == q(1))?;
        require(r.coordinates[..r.accepted[i]].iter().all(|c| c[i] == q(0)))?;
    }
    for (j, coords) in r.coordinates.iter().enumerate() {
        let mut v = vec![q(0); m];
        for (c, u) in coords.iter().zip(&r.columns) {
            scaled_add(b, &mut v, c, u)?;
        }
        require(v.iter().zip(a.rows()).all(|(x, row)| *x == row[j]))?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ldl {
    /// Unit lower triangular matrix. Cholesky column j is this column
    /// times the positive square root of diagonal[j].
    pub lower: Rows,
    pub diagonal: Vec<Rational>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Definiteness {
    Positive(Ldl),
    /// Leading principal block with a nonpositive determinant.
    NonPositive {
        block: Ldl,
        determinant: Rational,
    },
}

fn symmetric(a: &ExactMatrix) -> Result<(), Error> {
    let n = a.row_count();
    if n > 8 {
        return Err(Error::UnsupportedSize);
    }
    if n != a.column_count() {
        return Err(Error::InvalidInput);
    }
    for (i, row) in a.rows().iter().enumerate() {
        for (j, x) in row.iter().enumerate().take(i) {
            if *x != a.rows()[j][i] {
                return Err(Error::InvalidInput);
            }
        }
    }
    Ok(())
}

pub(super) fn ldl(b: &mut WorkBudget, a: &[Vec<Rational>]) -> Result<Definiteness, Error> {
    let n = a.len();
    let mut lower = vec![vec![q(0); n]; n];
    let mut diagonal = Vec::new();
    let mut determinant = q(1);
    for i in 0..n {
        for j in 0..=i {
            let mut x = a[i][j].clone();
            for (k, d) in diagonal.iter().enumerate().take(j) {
                let term = b.multiply_scalar(&lower[i][k], &lower[j][k])?;
                let scaled = b.multiply_scalar(&term, d)?;
                x = b.subtract_scalar(&x, &scaled)?;
            }
            if i == j {
                lower[i][j] = q(1);
                determinant = b.multiply_scalar(&determinant, &x)?;
                diagonal.push(x);
            } else {
                lower[i][j] = b.quotient(&x, &diagonal[j])?;
            }
        }
        if diagonal[i].numerator() <= &Integer::zero() {
            lower.truncate(i + 1);
            for row in &mut lower {
                row.truncate(i + 1);
            }
            let result = Definiteness::NonPositive {
                block: Ldl { lower, diagonal },
                determinant,
            };
            check_ldl(b, a, &result)?;
            return Ok(result);
        }
    }
    let result = Definiteness::Positive(Ldl { lower, diagonal });
    check_ldl(b, a, &result)?;
    Ok(result)
}

fn check_ldl(b: &mut WorkBudget, a: &[Vec<Rational>], result: &Definiteness) -> Result<(), Error> {
    let (r, failed) = match result {
        Definiteness::Positive(r) => (r, None),
        Definiteness::NonPositive { block, determinant } => (block, Some(determinant)),
    };
    let n = r.diagonal.len();
    require(n > 0 && n <= a.len() && r.lower.len() == n)?;
    let mut det = q(1);
    for (i, row) in r.lower.iter().enumerate() {
        require(row.len() == n && row[i] == q(1) && row[i + 1..].iter().all(|x| *x == q(0)))?;
        if i + 1 < n || failed.is_none() {
            require(r.diagonal[i].numerator() > &Integer::zero())?;
        }
        det = b.multiply_scalar(&det, &r.diagonal[i])?;
        let mut scaled = Vec::new();
        for (x, d) in row.iter().zip(&r.diagonal) {
            scaled.push(b.multiply_scalar(x, d)?);
        }
        for (j, other) in r.lower.iter().enumerate().take(i + 1) {
            require(dot(b, &scaled, other.iter())? == a[i][j])?;
        }
    }
    if let Some(expected) = failed {
        require(det == *expected && det.numerator() <= &Integer::zero())
    } else {
        require(n == a.len())
    }
}

pub fn definiteness(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Definiteness, Error> {
    let mut b = input(ctx, a)?;
    symmetric(a)?;
    ldl(&mut b, a.rows())
}

pub fn verify_definiteness(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    result: &Definiteness,
) -> Result<(), Error> {
    let mut b = input(ctx, a)?;
    symmetric(a)?;
    check_ldl(&mut b, a.rows(), result)
}

pub fn positive_solve(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    rhs: &[Rational],
) -> Result<Vec<Rational>, Error> {
    let mut b = system_input(ctx, a, rhs)?;
    symmetric(a)?;
    let Definiteness::Positive(r) = ldl(&mut b, a.rows())? else {
        return Err(Error::NotPositiveDefinite);
    };
    solve_factored(&mut b, a.rows(), &r, rhs)
}

fn solve_factored(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    r: &Ldl,
    rhs: &[Rational],
) -> Result<Vec<Rational>, Error> {
    let mut x = rhs.to_vec();
    for i in 0..x.len() {
        let t = dot(b, &r.lower[i][..i], x[..i].iter())?;
        x[i] = b.subtract_scalar(&x[i], &t)?;
    }
    for (v, d) in x.iter_mut().zip(&r.diagonal) {
        *v = b.quotient(v, d)?;
    }
    for i in (0..x.len()).rev() {
        let column = r.lower[i + 1..].iter().map(|row| &row[i]);
        let t = dot(b, &x[i + 1..], column)?;
        x[i] = b.subtract_scalar(&x[i], &t)?;
    }
    require(apply(b, a, &x)? == rhs)?;
    Ok(x)
}

#[test]
fn exact_factors() {
    let c = EvaluationContext::default();
    let a = ExactMatrix::new(&c, vec![vec![q(1), q(1)], vec![q(1), q(0)]]).unwrap();
    let mut r = gram_schmidt(&c, &a).unwrap();
    let half = Rational::new(1.into(), 2.into()).unwrap();
    assert_eq!(r.columns[1], [half.clone(), -half]);
    r.accepted.swap(0, 1);
    assert!(verify_orthogonal(&c, &a, &r).is_err());
    let bad = definiteness(&c, &a).unwrap();
    assert!(matches!(bad, Definiteness::NonPositive { .. }));
    let s = ExactMatrix::new(&c, vec![vec![q(2), q(1)], vec![q(1), q(2)]]).unwrap();
    let x = positive_solve(&c, &s, &[q(4), q(5)]).unwrap();
    assert_eq!(x, [q(1), q(2)]);
}
