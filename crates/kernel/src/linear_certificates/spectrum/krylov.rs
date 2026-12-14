//! Exact matrix dependence and generalized inverses over Q.
use super::*;

fn transpose(a: &[Vec<Rational>]) -> Rows {
    (0..a[0].len())
        .map(|j| a.iter().map(|row| row[j].clone()).collect())
        .collect()
}

/// First linear dependence among I, A, ..., A^n. Prior powers are
/// independent by the rank witness of the first consistent solve.
pub fn minimal(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Poly, Error> {
    minimal_checked(ctx, &mut prepare(ctx, a)?, a)
}

pub(in crate::linear_certificates) fn minimal_checked(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    a: &ExactMatrix,
) -> Result<Poly, Error> {
    let n = a.row_count();
    let mut power = vec![vec![q(0); n]; n];
    for (i, row) in power.iter_mut().enumerate() {
        row[i] = q(1);
    }
    let mut columns = vec![Vec::new(); n * n];
    for degree in 1..=n {
        for (row, entry) in columns.iter_mut().zip(power.iter().flatten()) {
            row.push(entry.clone());
        }
        power = product(b, &power, a.rows())?;
        let rhs: Vec<_> = power.iter().flatten().map(|x| -x).collect();
        let solved = solve_rows(b, &columns, &rhs)?;
        require(solved.rank.columns.len() == degree)?;
        match solved.solution {
            LinearSystemSolution::Inconsistent => continue,
            LinearSystemSolution::Infinite { .. } => return Err(Error::InvalidCertificate),
            LinearSystemSolution::Unique(mut coefficients) => {
                coefficients.push(q(1));
                let polynomial = Poly::new(coefficients);
                ctx.check_polynomial(&polynomial)?;
                let mut residual = vec![vec![q(0); n]; n];
                for x in polynomial.coefficients().iter().rev() {
                    residual = product(b, a.rows(), &residual)?;
                    for (i, row) in residual.iter_mut().enumerate() {
                        row[i] = b.add_scalar(&row[i], x)?;
                    }
                }
                require(residual.iter().flatten().all(|x| *x == q(0)))?;
                return Ok(polynomial);
            }
        }
    }
    Err(Error::InvalidCertificate)
}

fn penrose(b: &mut WorkBudget, a: &[Vec<Rational>], x: &[Vec<Rational>]) -> Result<(), Error> {
    let ax = product(b, a, x)?;
    let xa = product(b, x, a)?;
    require(ax == transpose(&ax) && xa == transpose(&xa))?;
    require(product(b, &ax, a)? == a)?;
    require(product(b, &xa, x)? == x)
}

/// Recheck all four Moore-Penrose conditions independently of construction.
pub fn verify_pseudoinverse(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    candidate: &[Vec<Rational>],
) -> Result<(), Error> {
    let (m, n) = (a.row_count(), a.column_count());
    if m > 16 || n > 16 {
        return Err(Error::UnsupportedSize);
    }
    require(candidate.len() == n && candidate.iter().all(|r| r.len() == m))?;
    let mut b = input(ctx, a)?;
    for row in candidate {
        admit(ctx, &mut b, row)?;
    }
    penrose(&mut b, a.rows(), candidate)
}

/// Project a least-squares representative back onto row(A) to remove
/// its null component. Doing this for every unit response gives A+.
/// This covers the zero matrix without inverting an empty Gram matrix.
pub fn pseudoinverse(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Rows, Error> {
    let (m, n) = (a.row_count(), a.column_count());
    if m > 16 || n > 16 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = input(ctx, a)?;
    let transposed = transpose(a.rows());
    let mut columns = Vec::new();
    for i in 0..m {
        let mut unit = vec![q(0); m];
        unit[i] = q(1);
        let fit = project_rows(&mut b, a.rows(), &unit)?;
        let x = representative(&fit.coefficients)?;
        let minimum = project_rows(&mut b, &transposed, x)?;
        require(apply(&mut b, a.rows(), &minimum.fitted)? == fit.fitted)?;
        columns.push(minimum.fitted);
    }
    let inverse = transpose(&columns);
    penrose(&mut b, a.rows(), &inverse)?;
    Ok(inverse)
}

#[test]
fn repeated_eigenvalue_and_rank_one_inverse() {
    let ctx = EvaluationContext::default();
    let identity = ExactMatrix::identity(&ctx, 3).unwrap();
    let p = minimal(&ctx, &identity).unwrap();
    assert_eq!(p.coefficients(), &[-q(1), q(1)]);
    let jordan = ExactMatrix::new(&ctx, vec![vec![q(1), q(1)], vec![q(0), q(1)]]).unwrap();
    let p = minimal(&ctx, &jordan).unwrap();
    assert_eq!(p.coefficients(), &[q(1), -q(2), q(1)]);
    let a = ExactMatrix::new(&ctx, vec![vec![q(1), q(1)]]).unwrap();
    let mut inverse = pseudoinverse(&ctx, &a).unwrap();
    let half = Rational::new(1.into(), 2.into()).unwrap();
    assert_eq!(inverse, vec![vec![half.clone()], vec![half]]);
    inverse[0][0] = q(1);
    inverse[1][0] = q(0);
    assert!(verify_pseudoinverse(&ctx, &a, &inverse).is_err());
    let zero = ExactMatrix::new(&ctx, vec![vec![q(0); 2]; 3]).unwrap();
    assert_eq!(pseudoinverse(&ctx, &zero).unwrap(), vec![vec![q(0); 3]; 2]);
}
