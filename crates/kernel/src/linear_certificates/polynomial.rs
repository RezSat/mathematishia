//! Dense Q[x] matrices. Inverse entries share the original determinant
//! denominator, including when cancellation would remove an exclusion.
use super::*;
use crate::RationalPolynomial as Poly;

pub mod canonical;
pub mod state;

pub type Matrix = Vec<Vec<Poly>>;

fn one() -> Poly {
    Poly::new(vec![q(1)])
}

fn shape(ctx: &EvaluationContext, b: &mut WorkBudget, a: &Matrix) -> Result<(), Error> {
    let n = a.first().map_or(0, Vec::len);
    if a.len() > 6 || n > 6 {
        return Err(Error::UnsupportedSize);
    }
    if n == 0 || a.iter().any(|row| row.len() != n) {
        return Err(Error::InvalidInput);
    }
    b.charge((a.len() * n) as u64)?;
    for p in a.iter().flatten() {
        if p.degree().is_some_and(|d| d > 8) {
            return Err(Error::UnsupportedSize);
        }
        ctx.check_polynomial(p)?;
        admit(ctx, b, p.coefficients())?;
    }
    Ok(())
}

pub fn add(ctx: &EvaluationContext, a: &Matrix, d: &Matrix) -> Result<Matrix, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    shape(ctx, &mut b, a)?;
    shape(ctx, &mut b, d)?;
    if a.len() != d.len() || a[0].len() != d[0].len() {
        return Err(Error::InvalidInput);
    }
    let mut result = a.clone();
    for (x, y) in result.iter_mut().flatten().zip(d.iter().flatten()) {
        *x = b.add(x, y)?;
    }
    Ok(result)
}

fn product(b: &mut WorkBudget, a: &Matrix, d: &Matrix) -> Result<Matrix, Error> {
    let mut result = vec![vec![Poly::zero(); d[0].len()]; a.len()];
    for (row, output) in a.iter().zip(&mut result) {
        for (x, other) in row.iter().zip(d) {
            for (slot, y) in output.iter_mut().zip(other) {
                let term = b.multiply(x, y)?;
                *slot = b.add(slot, &term)?;
            }
        }
    }
    Ok(result)
}

pub fn multiply(ctx: &EvaluationContext, a: &Matrix, d: &Matrix) -> Result<Matrix, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    shape(ctx, &mut b, a)?;
    shape(ctx, &mut b, d)?;
    if a[0].len() != d.len() {
        return Err(Error::InvalidInput);
    }
    product(&mut b, a, d)
}

fn bareiss(b: &mut WorkBudget, a: &Matrix) -> Result<Poly, Error> {
    let n = a.len();
    if n == 0 {
        return Ok(one());
    }
    let mut rows = a.clone();
    let mut negative = false;
    let mut previous = one();
    for k in 0..n - 1 {
        let Some(i) = (k..n).find(|&r| !rows[r][k].is_zero()) else {
            return Ok(Poly::zero());
        };
        if i != k {
            rows.swap(i, k);
            negative = !negative;
        }
        let (top, tail) = rows.split_at_mut(k + 1);
        let pivot = &top[k];
        for row in tail {
            let x = row[k].clone();
            for (slot, y) in row.iter_mut().zip(pivot).skip(k + 1) {
                let left = b.multiply(&pivot[k], slot)?;
                let right = b.multiply(&x, y)?;
                let diff = b.subtract(&left, &right)?;
                *slot = b.divide_exact(&diff, &previous)?;
            }
        }
        previous = pivot[k].clone();
    }
    let d = &rows[n - 1][n - 1];
    if negative {
        Ok(b.subtract(&Poly::zero(), d)?)
    } else {
        Ok(d.clone())
    }
}

// Independent last-row Laplace expansions, sharing subminors by column set.
pub(super) fn determinant_checked(b: &mut WorkBudget, a: &Matrix) -> Result<Poly, Error> {
    let det = bareiss(b, a)?;
    let size = 1usize << a.len();
    b.charge(size as u64)?;
    let mut minors = vec![Poly::zero(); size];
    minors[0] = one();
    for mask in 1..size {
        let row = mask.count_ones() as usize - 1;
        let mut sum = Poly::zero();
        let mut bits = mask;
        while bits != 0 {
            let j = bits.trailing_zeros() as usize;
            let term = b.multiply(&a[row][j], &minors[mask ^ (1 << j)])?;
            sum = if bits.count_ones().is_multiple_of(2) {
                b.subtract(&sum, &term)?
            } else {
                b.add(&sum, &term)?
            };
            bits &= bits - 1;
        }
        minors[mask] = sum;
    }
    require(det == minors[size - 1])?;
    Ok(det)
}

pub fn determinant(ctx: &EvaluationContext, a: &Matrix) -> Result<Poly, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    shape(ctx, &mut b, a)?;
    if a.len() != a[0].len() {
        return Err(Error::InvalidInput);
    }
    determinant_checked(&mut b, a)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inverse {
    adjugate: Matrix,
    determinant: Poly,
}

impl Inverse {
    pub fn numerators(&self) -> &Matrix {
        &self.adjugate
    }

    pub fn denominator(&self) -> &Poly {
        &self.determinant
    }

    pub fn specialize(&self, ctx: &EvaluationContext, x: &Rational) -> Result<Rows, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        admit(ctx, &mut b, std::slice::from_ref(x))?;
        let denominator = b.evaluate(&self.determinant, x)?;
        if denominator == q(0) {
            return Err(Error::Singular);
        }
        let mut values = Vec::new();
        for row in &self.adjugate {
            let mut output = Vec::new();
            for p in row {
                let value = b.evaluate(p, x)?;
                output.push(b.quotient(&value, &denominator)?);
            }
            values.push(output);
        }
        Ok(values)
    }
}

pub fn inverse(ctx: &EvaluationContext, a: &Matrix) -> Result<Inverse, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    shape(ctx, &mut b, a)?;
    let n = a.len();
    if n != a[0].len() {
        return Err(Error::InvalidInput);
    }
    if n > 4 {
        return Err(Error::UnsupportedSize);
    }
    inverse_with_budget(&mut b, a)
}

fn inverse_with_budget(b: &mut WorkBudget, a: &Matrix) -> Result<Inverse, Error> {
    let n = a.len();
    let determinant = determinant_checked(b, a)?;
    if determinant.is_zero() {
        return Err(Error::Singular);
    }
    let mut adjugate = vec![vec![Poly::zero(); n]; n];
    let mut scaled = adjugate.clone();
    for (i, row) in adjugate.iter_mut().enumerate() {
        scaled[i][i] = determinant.clone();
        for (j, slot) in row.iter_mut().enumerate() {
            let mut minor = a.clone();
            minor.remove(j);
            for r in &mut minor {
                r.remove(i);
            }
            let d = bareiss(b, &minor)?;
            *slot = if (i + j).is_multiple_of(2) {
                d
            } else {
                b.subtract(&Poly::zero(), &d)?
            };
        }
    }
    require(product(b, a, &adjugate)? == scaled)?;
    require(product(b, &adjugate, a)? == scaled)?;
    Ok(Inverse {
        adjugate,
        determinant,
    })
}

#[test]
fn excluded_values() {
    let c = EvaluationContext::default();
    let x = Poly::new(vec![q(0), q(1)]);
    let a = vec![vec![x.clone(), one()], vec![one(), x.clone()]];
    let inv = inverse(&c, &a).unwrap();
    let expected = Poly::new(vec![-q(1), q(0), q(1)]);
    assert_eq!(*inv.denominator(), expected);
    assert_eq!(inv.specialize(&c, &q(1)), Err(Error::Singular));
    assert_eq!(inv.specialize(&c, &q(0)).unwrap()[0][1], q(1));
    let diagonal = vec![vec![x, Poly::zero()], vec![Poly::zero(), one()]];
    let inv = inverse(&c, &diagonal).unwrap();
    assert_eq!(inv.specialize(&c, &q(0)), Err(Error::Singular));
    assert_eq!(inverse(&c, &vec![vec![Poly::zero()]]), Err(Error::Singular));
}
