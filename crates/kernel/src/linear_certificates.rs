//! Bounded rational matrix witnesses. The existing ExactMatrix routes
//! remain unchanged. Augmented elimination here tracks original row IDs
//! and row combinations for rank minors and inconsistency certificates.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, ExactMatrix, LinearSystemSolution};
use mathema::{Integer, Rational};

pub mod factors;
pub mod markov;
pub mod optimization;
pub mod polynomial;
pub mod sparse;
pub mod spectrum;
pub mod tensor;

type Rows = Vec<Vec<Rational>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    InvalidCertificate,
    Singular,
    NotPositiveDefinite,
    UnsupportedSize,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

fn require(ok: bool) -> Result<(), Error> {
    ok.then_some(()).ok_or(Error::InvalidCertificate)
}

fn q(n: usize) -> Rational {
    Rational::from(Integer::from(n as u64))
}

fn admit(ctx: &EvaluationContext, b: &mut WorkBudget, row: &[Rational]) -> Result<(), Error> {
    for x in row {
        ctx.check_rational(x)?;
        b.add_scalar(&q(0), x)?;
    }
    Ok(())
}

fn input(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<WorkBudget, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    for row in a.rows() {
        admit(ctx, &mut b, row)?;
    }
    Ok(b)
}

fn dot<'a>(
    b: &mut WorkBudget,
    x: &[Rational],
    y: impl Iterator<Item = &'a Rational>,
) -> Result<Rational, Error> {
    let mut sum = q(0);
    for (u, v) in x.iter().zip(y) {
        let term = b.multiply_scalar(u, v)?;
        sum = b.add_scalar(&sum, &term)?;
    }
    Ok(sum)
}

fn apply(b: &mut WorkBudget, a: &[Vec<Rational>], x: &[Rational]) -> Result<Vec<Rational>, Error> {
    a.iter().map(|r| dot(b, r, x.iter())).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lu {
    /// Row i of LU equals row permutation[i] of the input.
    pub permutation: Vec<usize>,
    pub lower: Rows,
    pub upper: Rows,
}

fn factor(b: &mut WorkBudget, a: &[Vec<Rational>]) -> Result<Lu, Error> {
    let n = a.len();
    let mut permutation: Vec<_> = (0..n).collect();
    let mut lower = vec![vec![q(0); n]; n];
    let mut upper = a.to_vec();
    for k in 0..n {
        let pivot = (k..n)
            .find(|&i| upper[i][k] != q(0))
            .ok_or(Error::Singular)?;
        upper.swap(k, pivot);
        lower.swap(k, pivot);
        permutation.swap(k, pivot);
        lower[k][k] = q(1);
        let pivot_row = upper[k].clone();
        for i in k + 1..n {
            let ratio = b.quotient(&upper[i][k], &pivot_row[k])?;
            for (x, y) in upper[i].iter_mut().zip(&pivot_row).skip(k) {
                let term = b.multiply_scalar(&ratio, y)?;
                *x = b.subtract_scalar(x, &term)?;
            }
            lower[i][k] = ratio;
        }
    }
    let lu = Lu {
        permutation,
        lower,
        upper,
    };
    check_lu(b, a, &lu)?;
    Ok(lu)
}

fn check_lu(b: &mut WorkBudget, a: &[Vec<Rational>], lu: &Lu) -> Result<(), Error> {
    let n = a.len();
    require(lu.permutation.len() == n && lu.upper.len() == n && lu.lower.len() == n)?;
    let mut seen = vec![false; n];
    for (i, &p) in lu.permutation.iter().enumerate() {
        require(p < n && !seen[p])?;
        seen[p] = true;
        require(lu.upper[i].len() == n && lu.lower[i].len() == n)?;
        require(lu.lower[i][i] == q(1) && lu.upper[i][i] != q(0))?;
        require(lu.lower[i][i + 1..].iter().all(|x| *x == q(0)))?;
        require(lu.upper[i][..i].iter().all(|x| *x == q(0)))?;
    }
    for (i, &p) in lu.permutation.iter().enumerate() {
        for j in 0..n {
            let value = dot(b, &lu.lower[i], lu.upper.iter().map(|r| &r[j]))?;
            require(value == a[p][j])?;
        }
    }
    Ok(())
}

pub fn lu(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Lu, Error> {
    if a.row_count() != a.column_count() {
        return Err(Error::InvalidInput);
    }
    factor(&mut input(ctx, a)?, a.rows())
}

pub fn verify_lu(ctx: &EvaluationContext, a: &ExactMatrix, proof: &Lu) -> Result<(), Error> {
    if a.row_count() != a.column_count() {
        return Err(Error::InvalidInput);
    }
    check_lu(&mut input(ctx, a)?, a.rows(), proof)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rank {
    pub rows: Vec<usize>,
    pub columns: Vec<usize>,
    /// LU of the selected nonsingular minor; absent at rank zero.
    pub minor: Option<Lu>,
    /// One vector per nonpivot column, identity on the free coordinates.
    pub kernel: Rows,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    pub rank: Rank,
    pub solution: LinearSystemSolution,
    /// Inconsistency requires y^T A=0 but y^T rhs nonzero.
    pub obstruction: Option<Vec<Rational>>,
}

pub(crate) fn solve_rows(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    rhs: &[Rational],
) -> Result<System, Error> {
    let (m, n) = (a.len(), a[0].len());
    let mut ids: Vec<_> = (0..m).collect();
    let mut aug = a.to_vec();
    for (i, row) in aug.iter_mut().enumerate() {
        row.push(rhs[i].clone());
        row.resize(n + 1 + m, q(0));
        row[n + 1 + i] = q(1);
    }
    let mut columns = Vec::new();
    for j in 0..n {
        let k = columns.len();
        let Some(i) = (k..m).find(|&i| aug[i][j] != q(0)) else {
            continue;
        };
        ids.swap(i, k);
        aug.swap(i, k);
        let scale = aug[k][j].clone();
        for x in &mut aug[k] {
            *x = b.quotient(x, &scale)?;
        }
        let pivot = aug[k].clone();
        for (i, row) in aug.iter_mut().enumerate() {
            if i != k && row[j] != q(0) {
                let factor = row[j].clone();
                for (x, y) in row.iter_mut().zip(&pivot) {
                    let term = b.multiply_scalar(&factor, y)?;
                    *x = b.subtract_scalar(x, &term)?;
                }
            }
        }
        columns.push(j);
    }
    ids.truncate(columns.len());
    let minor = if columns.is_empty() {
        None
    } else {
        Some(factor(b, &select(a, &ids, &columns))?)
    };
    let mut kernel = Vec::new();
    for j in (0..n).filter(|j| !columns.contains(j)) {
        let mut vector = vec![q(0); n];
        vector[j] = q(1);
        for (i, &p) in columns.iter().enumerate() {
            vector[p] = -&aug[i][j];
        }
        kernel.push(vector);
    }
    let obstruction = aug[columns.len()..]
        .iter()
        .find(|r| r[n] != q(0))
        .map(|r| r[n + 1..].to_vec());
    let solution = if obstruction.is_some() {
        LinearSystemSolution::Inconsistent
    } else {
        let mut particular = vec![q(0); n];
        for (i, &p) in columns.iter().enumerate() {
            particular[p] = aug[i][n].clone();
        }
        if kernel.is_empty() {
            LinearSystemSolution::Unique(particular)
        } else {
            LinearSystemSolution::Infinite {
                particular,
                nullspace_basis: kernel.clone(),
            }
        }
    };
    let result = System {
        rank: Rank {
            rows: ids,
            columns,
            minor,
            kernel,
        },
        solution,
        obstruction,
    };
    validate(b, a, rhs, &result)?;
    Ok(result)
}

fn select(a: &[Vec<Rational>], rows: &[usize], columns: &[usize]) -> Rows {
    rows.iter()
        .map(|&i| columns.iter().map(|&j| a[i][j].clone()).collect())
        .collect()
}

fn validate(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    rhs: &[Rational],
    s: &System,
) -> Result<(), Error> {
    let (m, n) = (a.len(), a[0].len());
    let r = &s.rank;
    let k = r.rows.len();
    require(k <= m.min(n) && r.columns.len() == k && r.kernel.len() == n - k)?;
    for (ids, bound) in [(&r.rows, m), (&r.columns, n)] {
        for (i, &j) in ids.iter().enumerate() {
            require(j < bound && !ids[..i].contains(&j))?;
        }
    }
    if k == 0 {
        require(r.minor.is_none())?;
    } else {
        let lu = r.minor.as_ref().ok_or(Error::InvalidCertificate)?;
        check_lu(b, &select(a, &r.rows, &r.columns), lu)?;
    }
    let free: Vec<_> = (0..n).filter(|j| !r.columns.contains(j)).collect();
    for (i, x) in r.kernel.iter().enumerate() {
        require(x.len() == n)?;
        for (j, &f) in free.iter().enumerate() {
            require(x[f] == q(usize::from(i == j)))?;
        }
        require(apply(b, a, x)?.iter().all(|x| *x == q(0)))?;
    }
    let x = match &s.solution {
        LinearSystemSolution::Inconsistent => {
            let y = s.obstruction.as_ref().ok_or(Error::InvalidCertificate)?;
            require(y.len() == m)?;
            for j in 0..n {
                require(dot(b, y, a.iter().map(|row| &row[j]))? == q(0))?;
            }
            return require(dot(b, y, rhs.iter())? != q(0));
        }
        LinearSystemSolution::Unique(x) => {
            require(k == n)?;
            x
        }
        LinearSystemSolution::Infinite {
            particular,
            nullspace_basis,
        } => {
            require(k < n && *nullspace_basis == r.kernel)?;
            particular
        }
    };
    require(s.obstruction.is_none() && x.len() == n)?;
    require(apply(b, a, x)? == rhs)
}

fn system_input(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    rhs: &[Rational],
) -> Result<WorkBudget, Error> {
    if rhs.len() != a.row_count() {
        return Err(Error::InvalidInput);
    }
    let mut b = input(ctx, a)?;
    admit(ctx, &mut b, rhs)?;
    Ok(b)
}

pub fn solve(ctx: &EvaluationContext, a: &ExactMatrix, rhs: &[Rational]) -> Result<System, Error> {
    solve_rows(&mut system_input(ctx, a, rhs)?, a.rows(), rhs)
}

pub fn verify(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    rhs: &[Rational],
    s: &System,
) -> Result<(), Error> {
    validate(&mut system_input(ctx, a, rhs)?, a.rows(), rhs, s)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    /// All coefficients producing this projection, certified against
    /// the exact Gram system. Its nullspace equals that of the design.
    pub coefficients: System,
    pub fitted: Vec<Rational>,
    pub residual: Vec<Rational>,
    pub sse: Rational,
}

fn normal_equations(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    y: &[Rational],
) -> Result<(Rows, Vec<Rational>), Error> {
    let p = a[0].len();
    let mut gram = vec![vec![q(0); p]; p];
    let mut rhs = vec![q(0); p];
    for (i, row) in gram.iter_mut().enumerate() {
        let x: Vec<_> = a.iter().map(|r| r[i].clone()).collect();
        for (j, slot) in row.iter_mut().enumerate() {
            *slot = dot(b, &x, a.iter().map(|r| &r[j]))?;
        }
        rhs[i] = dot(b, &x, y.iter())?;
    }
    Ok((gram, rhs))
}

fn representative(s: &System) -> Result<&[Rational], Error> {
    match &s.solution {
        LinearSystemSolution::Unique(x) => Ok(x),
        LinearSystemSolution::Infinite { particular, .. } => Ok(particular),
        LinearSystemSolution::Inconsistent => Err(Error::InvalidCertificate),
    }
}

fn project_rows(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    y: &[Rational],
) -> Result<Projection, Error> {
    let (gram, rhs) = normal_equations(b, a, y)?;
    let coefficients = solve_rows(b, &gram, &rhs)?;
    let fitted = apply(b, a, representative(&coefficients)?)?;
    let mut residual = Vec::with_capacity(y.len());
    for (v, pred) in y.iter().zip(&fitted) {
        residual.push(b.subtract_scalar(v, pred)?);
    }
    let sse = dot(b, &residual, residual.iter())?;
    let result = Projection {
        coefficients,
        fitted,
        residual,
        sse,
    };
    check_projection(b, a, y, &result)?;
    Ok(result)
}

fn check_projection(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    y: &[Rational],
    result: &Projection,
) -> Result<(), Error> {
    require(result.fitted.len() == y.len() && result.residual.len() == y.len())?;
    let x = representative(&result.coefficients)?;
    require(x.len() == a[0].len() && apply(b, a, x)? == result.fitted)?;
    for ((pred, r), actual) in result.fitted.iter().zip(&result.residual).zip(y) {
        require(b.add_scalar(pred, r)? == *actual)?;
    }
    let r = &result.residual;
    for j in 0..x.len() {
        require(dot(b, r, a.iter().map(|row| &row[j]))? == q(0))?;
    }
    for direction in &result.coefficients.rank.kernel {
        require(apply(b, a, direction)?.iter().all(|t| *t == q(0)))?;
    }
    require(dot(b, r, y.iter())? == result.sse)
}

pub fn project(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    y: &[Rational],
) -> Result<Projection, Error> {
    project_rows(&mut system_input(ctx, a, y)?, a.rows(), y)
}

pub fn verify_projection(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    y: &[Rational],
    result: &Projection,
) -> Result<(), Error> {
    let mut b = system_input(ctx, a, y)?;
    let (gram, rhs) = normal_equations(&mut b, a.rows(), y)?;
    validate(&mut b, &gram, &rhs, &result.coefficients)?;
    check_projection(&mut b, a.rows(), y, result)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regression {
    pub projection: Projection,
    pub residual_degrees: usize,
    /// Defined only for an explicit all-ones column and nonconstant response.
    pub r_squared: Option<Rational>,
}

/// Exact rational least squares only. No distributional inference.
/// Dependent designs return all minimizing coefficients, not a
/// silently chosen unique fit.
pub fn regression(
    ctx: &EvaluationContext,
    design: &[Vec<Rational>],
    y: &[Rational],
) -> Result<Regression, Error> {
    let n = design.len();
    let p = design.first().map_or(0, Vec::len);
    if n > 256 || p > 16 {
        return Err(Error::UnsupportedSize);
    }
    if p == 0 || n < p || n != y.len() || design.iter().any(|r| r.len() != p) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, y)?;
    for row in design {
        admit(ctx, &mut b, row)?;
    }
    let projection = project_rows(&mut b, design, y)?;
    let rank = projection.coefficients.rank.rows.len();
    let mut r_squared = None;
    if (0..p).any(|j| design.iter().all(|row| row[j] == q(1))) {
        let mut sum = q(0);
        for v in y {
            sum = b.add_scalar(&sum, v)?;
        }
        let mean = b.quotient(&sum, &q(n))?;
        let mut total = q(0);
        let mut explained = q(0);
        for (actual, fitted) in y.iter().zip(&projection.fitted) {
            let x = b.subtract_scalar(actual, &mean)?;
            let z = b.subtract_scalar(fitted, &mean)?;
            let xx = b.multiply_scalar(&x, &x)?;
            let zz = b.multiply_scalar(&z, &z)?;
            total = b.add_scalar(&total, &xx)?;
            explained = b.add_scalar(&explained, &zz)?;
        }
        require(b.add_scalar(&explained, &projection.sse)? == total)?;
        if total != q(0) {
            r_squared = Some(b.quotient(&explained, &total)?);
        }
    }
    Ok(Regression {
        projection,
        residual_degrees: n - rank,
        r_squared,
    })
}

#[test]
fn rank_and_obstruction() {
    let c = EvaluationContext::default();
    let a = ExactMatrix::new(&c, vec![vec![q(1), q(2)], vec![q(2), q(4)]]).unwrap();
    let rhs = [q(3), q(6)];
    let mut s = solve(&c, &a, &rhs).unwrap();
    assert_eq!(s.solution, a.solve(&c, &rhs).unwrap());
    s.rank.kernel.clear();
    assert!(verify(&c, &a, &rhs, &s).is_err());
    let bad = [q(3), q(7)];
    let mut t = solve(&c, &a, &bad).unwrap();
    assert_eq!(t.solution, LinearSystemSolution::Inconsistent);
    t.obstruction = Some(vec![q(0); 2]);
    assert!(verify(&c, &a, &bad, &t).is_err());
    assert_eq!(lu(&c, &a), Err(Error::Singular));
}

#[test]
fn projection_and_lu() {
    let c = EvaluationContext::default();
    let a = ExactMatrix::new(&c, vec![vec![q(0), q(1)], vec![q(1), q(0)]]).unwrap();
    let mut proof = lu(&c, &a).unwrap();
    assert_eq!(proof.permutation, [1, 0]);
    proof.permutation[0] = 0;
    assert!(verify_lu(&c, &a, &proof).is_err());
    let dependent = vec![vec![q(1), q(1)]; 2];
    let a = ExactMatrix::new(&c, dependent.clone()).unwrap();
    let y = [q(2), q(3)];
    let mut result = project(&c, &a, &y).unwrap();
    let half = Rational::new(5.into(), 2.into()).unwrap();
    assert_eq!(result.fitted, vec![half; 2]);
    result.fitted[0] = q(2);
    assert!(verify_projection(&c, &a, &y, &result).is_err());
    let r = regression(&c, &dependent, &[q(2), q(2)]).unwrap();
    assert_eq!(r.residual_degrees, 1);
    assert_eq!(r.r_squared, None);
    let x = vec![vec![q(1), q(0)], vec![q(1), q(1)], vec![q(1), q(2)]];
    let fit = regression(&c, &x, &[q(1), q(2), q(2)]).unwrap();
    let expected = Rational::new(1.into(), 6.into()).unwrap();
    assert_eq!(fit.projection.sse, expected);
}
