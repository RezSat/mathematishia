//! Complete square roots modulo a certified square-free integer.
//! Factors are supplied in increasing order. No constant-time guarantees.
use crate::integer_congruence::Meter;
use crate::prime_certificates::{admit, mod_pow, verify_prime};
use crate::{EvaluationContext, EvaluationError, PrimeCertificate, PrimeError, ResourceLimitKind};
use mathema::Integer;

const CAP: usize = 1024;

fn limit() -> PrimeError {
    EvaluationError::Limit(ResourceLimitKind::WorkUnits).into()
}

fn mul(m: &mut Meter, x: &Integer, y: &Integer, p: &Integer) -> Result<Integer, PrimeError> {
    let z = m.mul(x, y)?;
    Ok(m.divide(&z, p)?.1)
}

fn half(m: &mut Meter, x: &Integer) -> Result<Integer, PrimeError> {
    Ok(m.divide(x, &Integer::from(2))?.0)
}

fn local(m: &mut Meter, a: &Integer, p: &Integer) -> Result<Vec<Integer>, PrimeError> {
    let r = m.divide(a, p)?.1;
    if r.is_zero() || *p == Integer::from(2) {
        return Ok(vec![r]);
    }
    let one = Integer::one();
    let minus = m.sub(p, &one)?;
    let exponent = half(m, &minus)?;
    if mod_pow(m, &r, &exponent, p)? == minus {
        return Ok(Vec::new());
    }
    let mut q = minus.clone();
    let mut s = 0;
    while q.modulo_u32(2) == Some(0) {
        q = half(m, &q)?;
        s += 1;
    }
    let mut t = mod_pow(m, &r, &q, p)?;
    let mut e = m.add(&q, &one)?;
    e = half(m, &e)?;
    let mut x = mod_pow(m, &r, &e, p)?;
    if !t.is_one() {
        let mut c = None;
        for z in 2..=4097 {
            let z = Integer::from(z);
            if mod_pow(m, &z, &exponent, p)? == minus {
                c = Some(mod_pow(m, &z, &q, p)?);
                break;
            }
        }
        let mut c = c.ok_or_else(limit)?;
        // x^2 = r*t, ord(c)=2^s, ord(t) divides 2^(s-1).
        while !t.is_one() {
            let mut power = t.clone();
            let mut i = 0;
            while !power.is_one() && i < s {
                power = mul(m, &power, &power, p)?;
                i += 1;
            }
            if i >= s {
                return Err(PrimeError::InvalidCertificate);
            }
            for _ in 0..s - i - 1 {
                c = mul(m, &c, &c, p)?;
            }
            x = mul(m, &x, &c, p)?;
            c = mul(m, &c, &c, p)?;
            t = mul(m, &t, &c, p)?;
            s = i;
        }
    }
    let other = m.sub(p, &x)?;
    Ok(vec![x, other])
}

fn prepare(
    ctx: &EvaluationContext,
    a: &Integer,
    n: &Integer,
    factors: &[PrimeCertificate],
) -> Result<(Meter, Vec<Integer>), PrimeError> {
    admit(ctx, n, 2)?;
    if factors.is_empty() || factors.len() > 128 {
        return Err(PrimeError::InvalidInput);
    }
    if a.bit_len() > ctx.limits().max_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    let mut m = Meter::new(ctx);
    m.size(a.bit_len())?;
    let mut primes = Vec::new();
    let mut product = Integer::one();
    let mut nodes = 0;
    for cert in factors {
        if let PrimeCertificate::Lucas { n, .. } = cert {
            admit(ctx, n, 2)?;
        }
        let p = cert.value();
        if primes.last().is_some_and(|last| last >= &p) {
            return Err(PrimeError::InvalidInput);
        }
        verify_prime(&mut m, &p, cert, &mut nodes)?;
        product = m.mul(&product, &p)?;
        primes.push(p);
    }
    if product != *n {
        return Err(PrimeError::InvalidInput);
    }
    Ok((m, primes))
}

pub fn solve(
    ctx: &EvaluationContext,
    a: &Integer,
    n: &Integer,
    factors: &[PrimeCertificate],
) -> Result<Vec<Integer>, PrimeError> {
    let (mut m, primes) = prepare(ctx, a, n, factors)?;
    let mut sets = Vec::new();
    for p in &primes {
        let roots = local(&mut m, a, p)?;
        if roots.is_empty() {
            check(&mut m, a, n, &primes, &[])?;
            return Ok(Vec::new());
        }
        sets.push(roots);
    }
    let count = sets.iter().filter(|s| s.len() == 2).count();
    if count > CAP.ilog2() as usize {
        return Err(limit());
    }
    let mut roots = vec![Integer::zero()];
    let mut modulus = Integer::one();
    for (p, set) in primes.iter().zip(sets) {
        let exp = m.sub(p, &Integer::from(2))?;
        let inverse = mod_pow(&mut m, &modulus, &exp, p)?;
        let mut next = Vec::with_capacity(roots.len() * set.len());
        for x in roots {
            for y in &set {
                let diff = m.sub(y, &x)?;
                let k = mul(&mut m, &diff, &inverse, p)?;
                let delta = m.mul(&k, &modulus)?;
                next.push(m.add(&x, &delta)?);
            }
        }
        roots = next;
        modulus = m.mul(&modulus, p)?;
    }
    m.charge(12 * roots.len() as u64)?;
    roots.sort_unstable();
    check(&mut m, a, n, &primes, &roots)?;
    Ok(roots)
}

pub fn verify(
    ctx: &EvaluationContext,
    a: &Integer,
    n: &Integer,
    factors: &[PrimeCertificate],
    roots: &[Integer],
) -> Result<(), PrimeError> {
    let (mut m, primes) = prepare(ctx, a, n, factors)?;
    check(&mut m, a, n, &primes, roots)
}

fn check(
    m: &mut Meter,
    a: &Integer,
    n: &Integer,
    primes: &[Integer],
    roots: &[Integer],
) -> Result<(), PrimeError> {
    // Euler's criterion determines each local count without constructing
    // roots. CRT makes their product exact, including any zero factor.
    let mut count = 1usize;
    for p in primes {
        let r = m.divide(a, p)?.1;
        if !r.is_zero() && *p != Integer::from(2) {
            let minus = m.sub(p, &Integer::one())?;
            let e = half(m, &minus)?;
            if mod_pow(m, &r, &e, p)? == minus {
                count = 0;
                break;
            }
            count = (2 * count).min(CAP + 1);
        }
    }
    if count > CAP {
        return Err(limit());
    }
    if roots.len() != count {
        return Err(PrimeError::InvalidCertificate);
    }
    let residue = m.divide(a, n)?.1;
    for (i, x) in roots.iter().enumerate() {
        m.size(x.bit_len())?;
        if *x < Integer::zero()
            || x >= n
            || (i > 0 && roots[i - 1] >= *x)
            || mul(m, x, x, n)? != residue
        {
            return Err(PrimeError::InvalidCertificate);
        }
    }
    Ok(())
}

#[test]
fn local_and_composite() {
    use crate::{PrimeOutcome, classify_prime};
    let c = EvaluationContext::default();
    let prime = |p: i32| match classify_prime(&c, &p.into()).unwrap() {
        PrimeOutcome::Prime(cert) => cert,
        _ => panic!("expected prime"),
    };
    let roots = |a: i32, n: i32, f: &[PrimeCertificate]| solve(&c, &a.into(), &n.into(), f);
    assert_eq!(
        roots(10, 13, &[prime(13)]).unwrap(),
        [6, 7].map(Integer::from)
    );
    assert!(roots(3, 7, &[prime(7)]).unwrap().is_empty());
    let f = [prime(3), prime(5)];
    let r = roots(1, 15, &f).unwrap();
    assert_eq!(r, [1, 4, 11, 14].map(Integer::from));
    assert!(verify(&c, &1.into(), &15.into(), &f, &r[..3]).is_err());
    assert!(roots(1, 9, &[prime(3), prime(3)]).is_err());
    assert_eq!(roots(-1, 2, &[prime(2)]).unwrap(), [Integer::one()]);
}
