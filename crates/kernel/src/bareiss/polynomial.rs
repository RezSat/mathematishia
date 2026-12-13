//! Primitive pseudo-remainder sequences over Z[x], with exact identities.
//! GCD is primitive with positive leading coefficient (a Q[x] associate).
use super::*;

type Poly = Vec<Integer>;

fn trim(p: &mut Poly) {
    while p.last().is_some_and(Integer::is_zero) {
        p.pop();
    }
}

fn admit(ctx: &EvaluationContext, m: &mut Meter, p: &[Integer]) -> Result<(), Error> {
    if p.len() > 33 || p.len().saturating_sub(1) > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    m.charge(p.len() as u64)?;
    for x in p {
        if x.bit_len() > ctx.limits().max_scalar_bits {
            return Err(Error::UnsupportedSize);
        }
        m.size(x.bit_len())?;
    }
    Ok(())
}

fn scale(m: &mut Meter, p: &[Integer], c: &Integer) -> Result<Poly, Error> {
    let mut out = p.iter().map(|x| m.mul(x, c)).collect::<Result<Poly, _>>()?;
    trim(&mut out);
    Ok(out)
}

fn combine(m: &mut Meter, a: &[Integer], b: &[Integer], subtract: bool) -> Result<Poly, Error> {
    let zero = Integer::zero();
    let mut out = Vec::new();
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).unwrap_or(&zero);
        let y = b.get(i).unwrap_or(&zero);
        out.push(if subtract { m.sub(x, y)? } else { m.add(x, y)? });
    }
    trim(&mut out);
    Ok(out)
}

fn product(m: &mut Meter, a: &[Integer], b: &[Integer]) -> Result<Poly, Error> {
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    if a.len() + b.len() > 66 {
        return Err(Error::UnsupportedSize);
    }
    let mut out = vec![Integer::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let t = m.mul(x, y)?;
            out[i + j] = m.add(&out[i + j], &t)?;
        }
    }
    trim(&mut out);
    Ok(out)
}

fn power(m: &mut Meter, x: &Integer, k: usize) -> Result<Integer, Error> {
    let mut out = Integer::one();
    for _ in 0..k {
        out = m.mul(&out, x)?;
    }
    Ok(out)
}

fn exponent(a: &[Integer], b: &[Integer]) -> usize {
    if a.len() < b.len() {
        0
    } else {
        a.len() - b.len() + 1
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PseudoDivision {
    pub scale: Integer,
    pub quotient: Poly,
    pub remainder: Poly,
}

fn divide(m: &mut Meter, a: &[Integer], b: &[Integer]) -> Result<PseudoDivision, Error> {
    let c = b.last().ok_or(Error::InvalidInput)?;
    let k = exponent(a, b);
    let mut r = a.to_vec();
    let mut q = Vec::new();
    let mut steps = 0;
    while r.len() >= b.len() {
        let offset = r.len() - b.len();
        let leading = r.last().ok_or(Error::InvalidCertificate)?.clone();
        q = scale(m, &q, c)?;
        q.resize(q.len().max(offset + 1), Integer::zero());
        q[offset] = m.add(&q[offset], &leading)?;
        r = scale(m, &r, c)?;
        for (x, y) in r[offset..].iter_mut().zip(b) {
            let t = m.mul(&leading, y)?;
            *x = m.sub(x, &t)?;
        }
        trim(&mut r);
        steps += 1;
    }
    let remaining = power(m, c, k - steps)?;
    Ok(PseudoDivision {
        scale: power(m, c, k)?,
        quotient: scale(m, &q, &remaining)?,
        remainder: scale(m, &r, &remaining)?,
    })
}

fn check_division(
    ctx: &EvaluationContext,
    m: &mut Meter,
    a: &[Integer],
    b: &[Integer],
    proof: &PseudoDivision,
) -> Result<(), Error> {
    let c = b.last().ok_or(Error::InvalidInput)?;
    admit(ctx, m, &proof.quotient)?;
    admit(ctx, m, &proof.remainder)?;
    m.size(proof.scale.bit_len())?;
    require(proof.remainder.len() < b.len())?;
    require(proof.quotient.len() <= exponent(a, b))?;
    require(!proof.quotient.last().is_some_and(Integer::is_zero))?;
    require(!proof.remainder.last().is_some_and(Integer::is_zero))?;
    require(proof.scale == power(m, c, exponent(a, b))?)?;
    let left = scale(m, a, &proof.scale)?;
    let bq = product(m, b, &proof.quotient)?;
    require(left == combine(m, &bq, &proof.remainder, false)?)
}

fn inputs(
    ctx: &EvaluationContext,
    m: &mut Meter,
    a: &[Integer],
    b: &[Integer],
) -> Result<(Poly, Poly), Error> {
    admit(ctx, m, a)?;
    admit(ctx, m, b)?;
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    trim(&mut a);
    trim(&mut b);
    Ok((a, b))
}

/// Coefficients in ascending order. Zero is represented by an empty vector.
pub fn pseudo_divrem(
    ctx: &EvaluationContext,
    a: &[Integer],
    b: &[Integer],
) -> Result<PseudoDivision, Error> {
    let mut m = Meter::new(ctx);
    let (a, b) = inputs(ctx, &mut m, a, b)?;
    let result = divide(&mut m, &a, &b)?;
    check_division(ctx, &mut m, &a, &b, &result)?;
    Ok(result)
}

pub fn verify_pseudo_divrem(
    ctx: &EvaluationContext,
    a: &[Integer],
    b: &[Integer],
    proof: &PseudoDivision,
) -> Result<(), Error> {
    let mut m = Meter::new(ctx);
    let (a, b) = inputs(ctx, &mut m, a, b)?;
    check_division(ctx, &mut m, &a, &b, proof)
}

// Signed content: division makes the primitive part's leading term positive.
fn primitive(m: &mut Meter, p: &[Integer]) -> Result<(Integer, Poly), Error> {
    let mut c = Integer::zero();
    for x in p {
        c = m.gcd(&c, x)?;
    }
    let Some(leading) = p.last() else {
        return Ok((Integer::one(), Vec::new()));
    };
    if leading < &Integer::zero() {
        c = -c;
    }
    let out = p
        .iter()
        .map(|x| exact(m, x, &c))
        .collect::<Result<Poly, _>>()?;
    Ok((c, out))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimitiveGcd {
    pub gcd: Poly,
    pub divisions: Vec<PseudoDivision>,
}

/// The complete chain itself is a fraction-free Bezout certificate:
/// each remainder is a linear combination of the preceding pair over Q[x],
/// and the nonzero scaling/content factors are units in Q.
pub fn primitive_gcd(
    ctx: &EvaluationContext,
    a: &[Integer],
    b: &[Integer],
) -> Result<PrimitiveGcd, Error> {
    let mut m = Meter::new(ctx);
    let (a, b) = inputs(ctx, &mut m, a, b)?;
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut divisions = Vec::new();
    while !y.is_empty() {
        let step = divide(&mut m, &x, &y)?;
        let next = primitive(&mut m, &step.remainder)?.1;
        x = y;
        y = next;
        divisions.push(step);
    }
    let result = PrimitiveGcd {
        gcd: primitive(&mut m, &x)?.1,
        divisions,
    };
    check_gcd(ctx, &mut m, &a, &b, &result)?;
    Ok(result)
}

fn check_gcd(
    ctx: &EvaluationContext,
    m: &mut Meter,
    a: &[Integer],
    b: &[Integer],
    proof: &PrimitiveGcd,
) -> Result<(), Error> {
    require(proof.divisions.len() <= 34)?;
    admit(ctx, m, &proof.gcd)?;
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    for step in &proof.divisions {
        check_division(ctx, m, &x, &y, step)?;
        let next = primitive(m, &step.remainder)?.1;
        x = y;
        y = next;
    }
    require(y.is_empty())?;
    require(proof.gcd == primitive(m, &x)?.1)?;
    if !proof.gcd.is_empty() {
        for p in [a, b] {
            require(divide(m, p, &proof.gcd)?.remainder.is_empty())?;
        }
    }
    Ok(())
}

pub fn verify_primitive_gcd(
    ctx: &EvaluationContext,
    a: &[Integer],
    b: &[Integer],
    proof: &PrimitiveGcd,
) -> Result<(), Error> {
    let mut m = Meter::new(ctx);
    let (a, b) = inputs(ctx, &mut m, a, b)?;
    check_gcd(ctx, &mut m, &a, &b, proof)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(values: &[i32]) -> Poly {
        values.iter().copied().map(Integer::from).collect()
    }

    #[test]
    fn missing_scaling_and_negative_leading() {
        let c = EvaluationContext::default();
        let a = p(&[1, 0, 1]);
        let b = p(&[1, 2]);
        let mut d = pseudo_divrem(&c, &a, &b).unwrap();
        assert_eq!(d.scale, 4.into());
        assert_eq!(d.quotient, p(&[-1, 2]));
        assert_eq!(d.remainder, p(&[5]));
        d.scale = 2.into();
        assert!(verify_pseudo_divrem(&c, &a, &b, &d).is_err());
        let d = pseudo_divrem(&c, &p(&[0, 0, 1]), &p(&[-2])).unwrap();
        assert_eq!(d.scale, (-8).into());
        assert_eq!(d.quotient, p(&[0, 0, 4]));
        assert!(d.remainder.is_empty());
        assert!(pseudo_divrem(&c, &a, &[]).is_err());
        let d = pseudo_divrem(&c, &p(&[0, 0, 1, 2]), &b).unwrap();
        assert_eq!(d.scale, 8.into());
        assert_eq!(d.quotient, p(&[0, 0, 8]));
        assert!(d.remainder.is_empty());
        assert!(pseudo_divrem(&c, &p(&[1; 34]), &b).is_err());
    }

    #[test]
    fn primitive_gcd_checks_complete_chain() {
        let c = EvaluationContext::default();
        let a = p(&[-2, 0, 2]);
        let b = p(&[4, -4]);
        let mut g = primitive_gcd(&c, &a, &b).unwrap();
        assert_eq!(g.gcd, p(&[-1, 1]));
        verify_primitive_gcd(&c, &a, &b, &g).unwrap();
        g.divisions.clear();
        assert!(verify_primitive_gcd(&c, &a, &b, &g).is_err());
        assert_eq!(primitive_gcd(&c, &[], &b).unwrap().gcd, p(&[-1, 1]));
        assert!(primitive_gcd(&c, &[], &[]).unwrap().gcd.is_empty());
    }
}
