//! Modular upper degree bounds with exact common-divisor witnesses.
use super::*;
use crate::RationalPolynomial as Poly;

fn coefficients(f: &Poly, p: u32) -> Option<Vec<u32>> {
    let v: Vec<_> = f
        .coefficients()
        .iter()
        .map(|x| reduce(x, p))
        .collect::<Option<_>>()?;
    (*v.last()? != 0).then_some(v)
}

fn image(a: &Poly, b: &Poly, p: u32) -> Option<Vec<u32>> {
    let mut x = coefficients(a, p)?;
    let mut y = coefficients(b, p)?;
    while !y.is_empty() {
        let inv = power(*y.last()?, p - 2, p);
        while x.len() >= y.len() {
            let offset = x.len() - y.len();
            let factor = *x.last()? * inv % p;
            for (u, v) in x[offset..].iter_mut().zip(&y) {
                *u = (*u + p - factor * v % p) % p;
            }
            while x.last() == Some(&0) {
                x.pop();
            }
        }
        std::mem::swap(&mut x, &mut y);
    }
    let inv = power(*x.last()?, p - 2, p);
    for v in &mut x {
        *v = *v * inv % p;
    }
    Some(x)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommonDivisor {
    pub monic: Poly,
    /// Empty for exact Euclidean fallback, including zero inputs.
    pub degree_witnesses: Vec<u32>,
}

fn candidate(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    residues: &[u64],
    modulus: u64,
) -> Result<Option<Poly>, Error> {
    let mut terms = Vec::new();
    for &r in residues {
        let Some(x) = search(ctx, work, modulus, r, (modulus - 1) / 512, 256)? else {
            return Ok(None);
        };
        terms.push(x);
    }
    Ok(Some(Poly::new(terms)))
}

/// Denominators and leading coefficients must be units at every retained
/// prime. Thus a primitive integral common factor preserves its degree
/// after reduction. Exact division supplies the matching lower bound.
pub fn common_divisor(ctx: &EvaluationContext, a: &Poly, b: &Poly) -> Result<CommonDivisor, Error> {
    for f in [a, b] {
        if f.coefficients().len() > 33 {
            return Err(Error::UnsupportedSize);
        }
        ctx.check_polynomial(f)?;
    }
    let mut work = WorkBudget::new(ctx.limits());
    let mut primes = Vec::new();
    let mut residues = Vec::new();
    let mut modulus = 1;
    let size = a.coefficients().len() + b.coefficients().len();
    for p in [2, 3, 251, 241, 239, 233, 229] {
        work.charge((size * (64 + 4 * size)) as u64)?;
        require(crate::is_small_prime(p))?;
        let Some(v) = image(a, b, p) else {
            continue;
        };
        if residues.is_empty() || v.len() < residues.len() {
            residues = vec![0; v.len()];
            modulus = 1;
            primes.clear();
        }
        if v.len() == residues.len() {
            lift(&mut residues, &mut modulus, &v, p)?;
            primes.push(p);
        }
    }
    if !primes.is_empty()
        && let Some(g) = candidate(ctx, &mut work, &residues, modulus)?
        && g.degree() == Some(residues.len() - 1)
        && g.coefficients().last() == Some(&Rational::from(Integer::one()))
        && work.divide(a, &g)?.1.is_zero()
        && work.divide(b, &g)?.1.is_zero()
    {
        return Ok(CommonDivisor {
            monic: g,
            degree_witnesses: primes,
        });
    }
    Ok(CommonDivisor {
        monic: work.gcd(a, b)?,
        degree_witnesses: Vec::new(),
    })
}

#[test]
fn unlucky_degree_and_leading_coefficient() {
    let c = EvaluationContext::default();
    let q = |n: i32| Rational::from(Integer::from(n));
    let a = Poly::new(vec![q(-1), q(0), q(1)]);
    let b = Poly::new(vec![q(1), q(0), q(1)]);
    let g = common_divisor(&c, &a, &b).unwrap();
    assert_eq!(g.monic, Poly::new(vec![q(1)]));
    assert_eq!(g.degree_witnesses.first(), Some(&3));
    let f = Poly::new(vec![q(-1), q(2)]);
    let h = common_divisor(&c, &f, &f).unwrap();
    assert!(!h.degree_witnesses.contains(&2));
    let half = Rational::new((-1).into(), 2.into()).unwrap();
    assert_eq!(h.monic, Poly::new(vec![half, q(1)]));
    assert_eq!(common_divisor(&c, &a, &Poly::zero()).unwrap().monic, a);
}
