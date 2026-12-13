//! Fraction-free determinants, with row denominators and an independent
//! Euclidean elimination check. No change to ExactMatrix::determinant.
use crate::integer_congruence::Meter;
use crate::{EvaluationContext, EvaluationError, ExactMatrix};
use mathema::{Integer, Rational};

pub mod modular;
pub mod polynomial;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    InvalidCertificate,
    UnsupportedSize,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

pub(crate) fn require(ok: bool) -> Result<(), Error> {
    ok.then_some(()).ok_or(Error::InvalidCertificate)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Determinant {
    pub row_denominators: Vec<Integer>,
    pub integer_determinant: Integer,
    pub value: Rational,
}

pub(crate) fn exact(m: &mut Meter, a: &Integer, d: &Integer) -> Result<Integer, Error> {
    let (q, r) = m.divide(a, d)?;
    require(r.is_zero())?;
    Ok(q)
}

// Caller admits shape and scalar sizes before cloning.
pub(crate) fn integer_det(m: &mut Meter, mut a: Vec<Vec<Integer>>) -> Result<Integer, Error> {
    let n = a.len();
    let mut previous = Integer::one();
    let mut negative = false;
    for k in 0..n - 1 {
        m.charge(n as u64)?;
        let Some(i) = (k..n).find(|&i| !a[i][k].is_zero()) else {
            return Ok(Integer::zero());
        };
        if i != k {
            a.swap(k, i);
            negative = !negative;
        }
        let (prior, tail) = a.split_at_mut(k + 1);
        let pivot = &prior[k];
        for row in tail {
            let factor = row[k].clone();
            for (x, y) in row.iter_mut().zip(pivot).skip(k + 1) {
                let left = m.mul(&pivot[k], x)?;
                let right = m.mul(&factor, y)?;
                let difference = m.sub(&left, &right)?;
                *x = exact(m, &difference, &previous)?;
            }
            row[k] = Integer::zero();
        }
        previous = pivot[k].clone();
    }
    let last = &a[n - 1][n - 1];
    Ok(if negative { -last } else { last.clone() })
}

struct Cleared {
    rows: Vec<Vec<Integer>>,
    scales: Vec<Integer>,
    denominator: Integer,
}

fn clear(ctx: &EvaluationContext, m: &mut Meter, a: &ExactMatrix) -> Result<Cleared, Error> {
    let n = a.rows().len();
    if n == 0 || a.rows()[0].len() != n {
        return Err(Error::InvalidInput);
    }
    if n > 16 {
        return Err(Error::UnsupportedSize);
    }
    m.charge((n * n) as u64)?;
    let mut rows = Vec::new();
    let mut scales = Vec::new();
    let mut denominator = Integer::one();
    for row in a.rows() {
        let mut scale = Integer::one();
        for x in row {
            ctx.check_rational(x)?;
            m.size(x.numerator().bit_len())?;
            let gcd = m.gcd(&scale, x.denominator())?;
            let quotient = exact(m, x.denominator(), &gcd)?;
            scale = m.mul(&scale, &quotient)?;
        }
        let mut integers = Vec::new();
        for x in row {
            let factor = exact(m, &scale, x.denominator())?;
            integers.push(m.mul(&factor, x.numerator())?);
        }
        denominator = m.mul(&denominator, &scale)?;
        scales.push(scale);
        rows.push(integers);
    }
    Ok(Cleared {
        rows,
        scales,
        denominator,
    })
}

fn check(m: &mut Meter, input: Cleared, answer: &Determinant) -> Result<(), Error> {
    require(input.scales == answer.row_denominators)?;
    m.size(answer.integer_determinant.bit_len())?;
    m.size(answer.value.numerator().bit_len())?;
    m.size(answer.value.denominator().bit_len())?;
    // Preserve determinant up to sign with row additions and exchanges.
    let mut a = input.rows;
    let n = a.len();
    let mut product = Integer::one();
    for k in 0..n {
        for i in k + 1..n {
            while !a[i][k].is_zero() {
                let quotient = m.divide(&a[k][k], &a[i][k])?.0;
                let (top, bottom) = a.split_at_mut(i);
                for (x, y) in top[k].iter_mut().zip(&bottom[0]).skip(k) {
                    let term = m.mul(&quotient, y)?;
                    *x = m.sub(x, &term)?;
                }
                a.swap(k, i);
                product = -product;
            }
        }
        product = m.mul(&product, &a[k][k])?;
        if product.is_zero() {
            break;
        }
    }
    require(product == answer.integer_determinant)?;
    let left = m.mul(&product, answer.value.denominator())?;
    let right = m.mul(&input.denominator, answer.value.numerator())?;
    require(left == right)
}

pub fn determinant(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Determinant, Error> {
    let mut m = Meter::new(ctx);
    let input = clear(ctx, &mut m, a)?;
    let det = integer_det(&mut m, input.rows.clone())?;
    let value = Rational::new(det.clone(), input.denominator.clone())
        .map_err(|_| Error::InvalidCertificate)?;
    ctx.check_rational(&value)?;
    let result = Determinant {
        row_denominators: input.scales.clone(),
        integer_determinant: det,
        value,
    };
    check(&mut m, input, &result)?;
    Ok(result)
}

pub fn verify(ctx: &EvaluationContext, a: &ExactMatrix, answer: &Determinant) -> Result<(), Error> {
    let mut m = Meter::new(ctx);
    let input = clear(ctx, &mut m, a)?;
    check(&mut m, input, answer)
}

#[test]
fn swaps_and_scaling() {
    let c = EvaluationContext::default();
    let frac = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let row = vec![frac(0, 1), frac(1, 2)];
    let other = vec![frac(1, 3), frac(0, 1)];
    let a = ExactMatrix::new(&c, vec![row, other]).unwrap();
    let mut answer = determinant(&c, &a).unwrap();
    assert_eq!(answer.value, frac(-1, 6));
    assert_eq!(answer.value, a.determinant(&c).unwrap());
    answer.row_denominators.swap(0, 1);
    assert!(verify(&c, &a, &answer).is_err());
}
