//! Small-prime images, mixed-radix lifting and exact verification.
use super::*;
use crate::budget::WorkBudget;

pub mod convolution;
pub mod polynomial;

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Distinct answers would give a nonzero cross difference divisible by
/// modulus and strictly smaller in magnitude. Exhaust all denominators.
pub fn reconstruct(
    ctx: &EvaluationContext,
    modulus: u64,
    residue: u64,
    height: u64,
    limit: u32,
) -> Result<Option<Rational>, Error> {
    let mut work = WorkBudget::new(ctx.limits());
    search(ctx, &mut work, modulus, residue, height, limit)
}

fn search(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    modulus: u64,
    residue: u64,
    height: u64,
    limit: u32,
) -> Result<Option<Rational>, Error> {
    if modulus < 2 || residue >= modulus || limit == 0 {
        return Err(Error::InvalidInput);
    }
    if limit > 4096 || modulus > i64::MAX as u64 {
        return Err(Error::UnsupportedSize);
    }
    if 2 * height as u128 * limit as u128 >= modulus as u128 {
        return Err(Error::InvalidInput);
    }
    for d in 1..=u64::from(limit) {
        work.charge(32)?;
        let r = (residue as u128 * d as u128 % modulus as u128) as i64;
        let a = if r as u64 > height {
            r - modulus as i64
        } else {
            r
        };
        if a.unsigned_abs() <= height && gcd(d, modulus) == 1 && gcd(a.unsigned_abs(), d) == 1 {
            let value = Rational::new(a.into(), d.into()).map_err(|_| Error::InvalidCertificate)?;
            ctx.check_rational(&value)?;
            return Ok(Some(value));
        }
    }
    Ok(None)
}

// Callers use at most seven distinct primes <= 251, hence 56-bit lifts.
fn power(mut a: u32, mut k: u32, p: u32) -> u32 {
    let mut x = 1;
    while k != 0 {
        if k & 1 == 1 {
            x = x * a % p;
        }
        a = a * a % p;
        k >>= 1;
    }
    x
}

fn lift(values: &mut [u64], modulus: &mut u64, image: &[u32], p: u32) -> Result<(), Error> {
    let prime = u64::from(p);
    let base = (*modulus % prime) as u32;
    require(base != 0 && values.len() == image.len())?;
    let inverse = power(base, p - 2, p);
    for (x, &r) in values.iter_mut().zip(image) {
        let delta = (r + p - (*x % prime) as u32) * inverse % p;
        *x += *modulus * u64::from(delta);
        require(*x % prime == u64::from(r))?;
    }
    *modulus *= prime;
    Ok(())
}

fn reduce(x: &Rational, p: u32) -> Option<u32> {
    let d = x.denominator().modulo_u32(p)?;
    let a = x.numerator().modulo_u32(p)?;
    (d != 0).then(|| a * power(d, p - 2, p) % p)
}

fn eliminate(rows: &[Vec<Rational>], p: u32) -> Option<Vec<u32>> {
    let mut a = rows
        .iter()
        .map(|row| row.iter().map(|x| reduce(x, p)).collect())
        .collect::<Option<Vec<Vec<_>>>>()?;
    let n = a.len();
    for k in 0..n {
        let pivot = (k..n).find(|&i| a[i][k] != 0)?;
        a.swap(k, pivot);
        let inv = power(a[k][k], p - 2, p);
        for x in &mut a[k] {
            *x = *x * inv % p;
        }
        let normalized = a[k].clone();
        for (i, row) in a.iter_mut().enumerate() {
            if i != k {
                let factor = row[k];
                for (x, y) in row.iter_mut().zip(&normalized) {
                    *x = (*x + p - factor * y % p) % p;
                }
            }
        }
    }
    Some(a.iter().map(|row| row[n]).collect())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution {
    pub values: Vec<Rational>,
    pub primes: Vec<u32>,
    pub residues: Vec<u64>,
    pub modulus: u64,
}

/// Augmented n by n+1 system. Invert denominators directly, skipping primes
/// dividing any of them. A good image proves full rank. None means unresolved.
pub fn solve(ctx: &EvaluationContext, rows: &[Vec<Rational>]) -> Result<Option<Solution>, Error> {
    let n = rows.len();
    if n > 8 {
        return Err(Error::UnsupportedSize);
    }
    if n == 0 || rows.iter().any(|r| r.len() != n + 1) {
        return Err(Error::InvalidInput);
    }
    let mut work = WorkBudget::new(ctx.limits());
    for x in rows.iter().flatten() {
        ctx.check_rational(x)?;
        if x.numerator().bit_len().max(x.denominator().bit_len()) > 256 {
            return Err(Error::UnsupportedSize);
        }
    }
    let mut primes = Vec::new();
    let mut residues = vec![0; n];
    let mut modulus = 1;
    for p in [3, 251, 241, 239, 233, 229, 227] {
        work.charge((n * (n + 1) * (32 + 4 * n)) as u64)?;
        require(crate::is_small_prime(p))?;
        if let Some(image) = eliminate(rows, p) {
            lift(&mut residues, &mut modulus, &image, p)?;
            primes.push(p);
        }
    }
    if primes.is_empty() {
        return Ok(None);
    }
    let mut values = Vec::new();
    for &r in &residues {
        let Some(x) = search(ctx, &mut work, modulus, r, (modulus - 1) / 512, 256)? else {
            return Ok(None);
        };
        values.push(x);
    }
    for row in rows {
        let mut sum = Rational::from(Integer::zero());
        for (a, x) in row.iter().zip(&values) {
            let term = work.multiply_scalar(a, x)?;
            sum = work.add_scalar(&sum, &term)?;
        }
        if sum != row[n] {
            return Ok(None);
        }
    }
    Ok(Some(Solution {
        values,
        primes,
        residues,
        modulus,
    }))
}

/// Replay all rank images, the CRT and the exact rational residual.
pub fn verify_solution(
    ctx: &EvaluationContext,
    rows: &[Vec<Rational>],
    proof: &Solution,
) -> Result<(), Error> {
    require(proof.values.len() <= 8)?;
    for x in &proof.values {
        ctx.check_rational(x)?;
    }
    require(solve(ctx, rows)?.as_ref() == Some(proof))
}

#[test]
fn uniqueness_and_bad_primes() {
    let c = EvaluationContext::default();
    let q = |a: i32, d: i32| Rational::new(a.into(), d.into()).unwrap();
    for (r, a) in [(34, 1), (67, -1)] {
        assert_eq!(reconstruct(&c, 101, r, 5, 5), Ok(Some(q(a, 3))));
    }
    assert_eq!(reconstruct(&c, 101, 0, 0, 5), Ok(Some(q(0, 1))));
    assert_eq!(reconstruct(&c, 101, 50, 1, 1), Ok(None));
    assert_eq!(reconstruct(&c, 10, 1, 3, 2), Err(Error::InvalidInput));
    let first = vec![q(1, 1), q(1, 2), q(1, 2)];
    let rows = [first.clone(), vec![q(1, 1), q(2, 1), q(0, 1)]];
    let mut s = solve(&c, &rows).unwrap().unwrap();
    assert_eq!(s.values, [q(2, 3), q(-1, 3)]);
    assert!(!s.primes.contains(&3));
    verify_solution(&c, &rows, &s).unwrap();
    s.residues[0] ^= 1;
    assert!(verify_solution(&c, &rows, &s).is_err());
    assert_eq!(solve(&c, &[first.clone(), first]), Ok(None));
}
