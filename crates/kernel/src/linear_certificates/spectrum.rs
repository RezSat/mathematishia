//! Exact characteristic polynomials and rational eigenspaces.
//! A remaining factor is explicitly unresolved over extension fields.
use super::*;
use crate::RationalPolynomial as Poly;

pub mod generalized;
pub mod krylov;
pub mod pca;

fn prepare(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<WorkBudget, Error> {
    if a.row_count() != a.column_count() {
        return Err(Error::InvalidInput);
    }
    if a.row_count() > 8 || a.row_count() > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    input(ctx, a)
}

fn product(b: &mut WorkBudget, a: &[Vec<Rational>], d: &[Vec<Rational>]) -> Result<Rows, Error> {
    let mut result = vec![vec![q(0); d[0].len()]; a.len()];
    for (row, output) in a.iter().zip(&mut result) {
        for (j, slot) in output.iter_mut().enumerate() {
            *slot = dot(b, row, d.iter().map(|r| &r[j]))?;
        }
    }
    Ok(result)
}

fn characteristic_checked(b: &mut WorkBudget, a: &ExactMatrix) -> Result<Poly, Error> {
    let n = a.row_count();
    let mut state = vec![vec![q(0); n]; n];
    for (i, row) in state.iter_mut().enumerate() {
        row[i] = q(1);
    }
    let mut coefficients = vec![q(1)];
    for k in 1..=n {
        state = product(b, a.rows(), &state)?;
        let mut trace = q(0);
        for (i, row) in state.iter().enumerate() {
            trace = b.add_scalar(&trace, &row[i])?;
        }
        let c = b.quotient(&(-trace), &q(k))?;
        for (i, row) in state.iter_mut().enumerate() {
            row[i] = b.add_scalar(&row[i], &c)?;
        }
        coefficients.push(c);
    }
    coefficients.reverse();
    let poly = Poly::new(coefficients);
    verify_poly(b, a, &poly)?;
    Ok(poly)
}

pub fn characteristic(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Poly, Error> {
    characteristic_checked(&mut prepare(ctx, a)?, a)
}

pub fn verify_characteristic(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    poly: &Poly,
) -> Result<(), Error> {
    verify_poly(&mut prepare(ctx, a)?, a, poly)
}

fn verify_poly(b: &mut WorkBudget, a: &ExactMatrix, poly: &Poly) -> Result<(), Error> {
    let n = a.row_count();
    require(poly.degree() == Some(n) && poly.coefficients()[n] == q(1))?;
    // Equality at n+1 different points suffices by the degree bound.
    for t in 0..=n {
        let mut rows = a.rows().to_vec();
        for (i, row) in rows.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = b.subtract_scalar(&q(if i == j { t } else { 0 }), x)?;
            }
        }
        let det = match factor(b, &rows) {
            Err(Error::Singular) => q(0),
            Err(e) => return Err(e),
            Ok(lu) => {
                let mut value = q(1);
                for (i, &id) in lu.permutation.iter().enumerate() {
                    value = b.multiply_scalar(&value, &lu.upper[i][i])?;
                    for &prior in &lu.permutation[..i] {
                        if prior > id {
                            value = -value;
                        }
                    }
                }
                value
            }
        };
        require(b.evaluate(poly, &q(t))? == det)?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eigenspace {
    pub eigenvalue: Rational,
    pub multiplicity: usize,
    /// Kernel of A - lambda I, with rank proof.
    pub rank: Rank,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Diagonalization {
    Unresolved(Poly),
    Defective,
    Complete {
        vectors: Rows,
        diagonal: Vec<Rational>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spectrum {
    pub characteristic: Poly,
    pub spaces: Vec<Eigenspace>,
    pub diagonalization: Diagonalization,
}

// Bounded divisor scan. Exhausting a cap leaves the factor unresolved.
fn divisors(b: &mut WorkBudget, x: &Integer) -> Result<Vec<Integer>, Error> {
    let Some(n) = x.try_i64().map(i64::unsigned_abs) else {
        return Ok(Vec::new());
    };
    if n > 100_000_000 {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    b.charge(n.isqrt())?;
    for i in 1..=n.isqrt() {
        if n.is_multiple_of(i) {
            result.push(Integer::from(i));
            if n / i != i {
                result.push(Integer::from(n / i));
            }
        }
    }
    Ok(result)
}

fn root(b: &mut WorkBudget, p: &Poly) -> Result<Option<Rational>, Error> {
    let c = &p.coefficients()[0];
    if *c == q(0) || p.degree() == Some(1) {
        return Ok(Some(-c));
    }
    let mut scale = q(1);
    for x in p.coefficients() {
        let d = Rational::from(x.denominator().clone());
        scale = b.multiply_scalar(&scale, &d)?;
    }
    let constant = b.multiply_scalar(&scale, c)?;
    let num = divisors(b, constant.numerator())?;
    let den = divisors(b, scale.numerator())?;
    if num.len() * den.len() > 4096 {
        return Ok(None);
    }
    for x in &num {
        for y in &den {
            let t = Rational::new(x.clone(), y.clone()).map_err(|_| Error::InvalidCertificate)?;
            for candidate in [-&t, t] {
                if b.evaluate(p, &candidate)? == q(0) {
                    return Ok(Some(candidate));
                }
            }
        }
    }
    Ok(None)
}

pub fn rational_spectrum(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Spectrum, Error> {
    rational_spectrum_checked(&mut prepare(ctx, a)?, a)
}

pub(super) fn rational_spectrum_checked(
    b: &mut WorkBudget,
    a: &ExactMatrix,
) -> Result<Spectrum, Error> {
    let characteristic = characteristic_checked(b, a)?;
    let n = a.row_count();
    let mut remaining = characteristic.clone();
    let mut spaces = Vec::new();
    let mut vectors = vec![Vec::new(); n];
    let mut diagonal = Vec::new();
    while remaining.degree().is_some_and(|d| d > 0) {
        let Some(lambda) = root(b, &remaining)? else {
            break;
        };
        let divisor = Poly::new(vec![-&lambda, q(1)]);
        let mut multiplicity = 0;
        while b.evaluate(&remaining, &lambda)? == q(0) {
            remaining = b.divide_exact(&remaining, &divisor)?;
            multiplicity += 1;
        }
        let mut shifted = a.rows().to_vec();
        for (i, row) in shifted.iter_mut().enumerate() {
            row[i] = b.subtract_scalar(&row[i], &lambda)?;
        }
        let rank = solve_rows(b, &shifted, &vec![q(0); n])?.rank;
        require(!rank.kernel.is_empty() && rank.kernel.len() <= multiplicity)?;
        for vector in &rank.kernel {
            let image = apply(b, a.rows(), vector)?;
            for (i, x) in vector.iter().enumerate() {
                require(b.multiply_scalar(x, &lambda)? == image[i])?;
                vectors[i].push(x.clone());
            }
            diagonal.push(lambda.clone());
        }
        spaces.push(Eigenspace {
            eigenvalue: lambda,
            multiplicity,
            rank,
        });
    }
    let diagonalization = if remaining != Poly::new(vec![q(1)]) {
        Diagonalization::Unresolved(remaining)
    } else if diagonal.len() < n {
        Diagonalization::Defective
    } else {
        require(diagonal.len() == n)?;
        factor(b, &vectors)?;
        Diagonalization::Complete { vectors, diagonal }
    };
    Ok(Spectrum {
        characteristic,
        spaces,
        diagonalization,
    })
}

#[test]
fn split_and_defective() {
    let c = EvaluationContext::default();
    let a = ExactMatrix::new(&c, vec![vec![q(1), q(1)], vec![q(0), q(1)]]).unwrap();
    let s = rational_spectrum(&c, &a).unwrap();
    assert_eq!(s.characteristic, Poly::new(vec![q(1), -q(2), q(1)]));
    assert_eq!(s.diagonalization, Diagonalization::Defective);
    assert_eq!(s.spaces[0].multiplicity, 2);
    assert_eq!(s.spaces[0].rank.kernel.len(), 1);
    let i = ExactMatrix::identity(&c, 3).unwrap();
    let t = rational_spectrum(&c, &i).unwrap();
    assert_eq!(t.spaces[0].rank.kernel.len(), 3);
    assert!(verify_characteristic(&c, &i, &s.characteristic).is_err());
    let r = ExactMatrix::new(&c, vec![vec![q(0), -q(1)], vec![q(1), q(0)]]).unwrap();
    let u = rational_spectrum(&c, &r).unwrap();
    assert!(matches!(u.diagonalization, Diagonalization::Unresolved(_)));
}
