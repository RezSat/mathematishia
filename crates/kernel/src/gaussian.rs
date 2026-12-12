//! Gaussian Euclidean arithmetic with nearest-even component rounding.
use crate::integer_congruence::Meter;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};
use mathema::Integer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidCertificate,
    InvalidModulus,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gaussian {
    pub re: Integer,
    pub im: Integer,
}

fn z(re: i32, im: i32) -> Gaussian {
    Gaussian {
        re: Integer::from(re),
        im: Integer::from(im),
    }
}

impl Gaussian {
    fn size(&self, m: &Meter) -> Result<(), Error> {
        m.size(self.re.bit_len().max(self.im.bit_len()))?;
        Ok(())
    }

    fn norm(&self, m: &mut Meter) -> Result<Integer, Error> {
        let a = m.mul(&self.re, &self.re)?;
        let b = m.mul(&self.im, &self.im)?;
        Ok(m.add(&a, &b)?)
    }

    fn rotate(&self) -> Self {
        Self {
            re: -&self.im,
            im: self.re.clone(),
        }
    }

    fn canonical(&self) -> bool {
        self.re > Integer::zero() && self.im >= Integer::zero()
    }

    fn mul(&self, m: &mut Meter, y: &Self) -> Result<Self, Error> {
        let ac = m.mul(&self.re, &y.re)?;
        let bd = m.mul(&self.im, &y.im)?;
        let ad = m.mul(&self.re, &y.im)?;
        let bc = m.mul(&self.im, &y.re)?;
        Ok(Self {
            re: m.sub(&ac, &bd)?,
            im: m.add(&ad, &bc)?,
        })
    }

    fn sub(&self, m: &mut Meter, y: &Self) -> Result<Self, Error> {
        Ok(Self {
            re: m.sub(&self.re, &y.re)?,
            im: m.sub(&self.im, &y.im)?,
        })
    }
}

fn input(ctx: &EvaluationContext, x: &Gaussian, y: &Gaussian) -> Result<Meter, Error> {
    let mut m = Meter::new(ctx);
    m.charge(1)?;
    for a in [x, y] {
        if a.re.bit_len().max(a.im.bit_len()) > ctx.limits().max_scalar_bits {
            return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
        }
        a.size(&m)?;
    }
    Ok(m)
}

fn nearest(m: &mut Meter, x: &Integer, d: &Integer) -> Result<Integer, Error> {
    let (q, r) = m.divide(x, d)?;
    let twice = m.add(&r, &r)?;
    if twice > *d || (twice == *d && q.modulo_u32(2) == Some(1)) {
        Ok(m.add(&q, &Integer::one())?)
    } else {
        Ok(q)
    }
}

fn conjugate(x: &Gaussian) -> Gaussian {
    Gaussian {
        re: x.re.clone(),
        im: -&x.im,
    }
}

fn div_rem(m: &mut Meter, x: &Gaussian, y: &Gaussian) -> Result<(Gaussian, Gaussian), Error> {
    let d = y.norm(m)?;
    if d.is_zero() {
        return Err(EvaluationError::DivisionByZero.into());
    }
    let a = x.mul(m, &conjugate(y))?;
    let q = Gaussian {
        re: nearest(m, &a.re, &d)?,
        im: nearest(m, &a.im, &d)?,
    };
    let product = q.mul(m, y)?;
    let r = x.sub(m, &product)?;
    let norm = r.norm(m)?;
    require(m.add(&norm, &norm)? <= d)?;
    Ok((q, r))
}

pub fn divide(
    ctx: &EvaluationContext,
    x: &Gaussian,
    y: &Gaussian,
) -> Result<(Gaussian, Gaussian), Error> {
    div_rem(&mut input(ctx, x, y)?, x, y)
}

pub fn verify_division(
    ctx: &EvaluationContext,
    x: &Gaussian,
    y: &Gaussian,
    q: &Gaussian,
    r: &Gaussian,
) -> Result<(), Error> {
    let mut m = input(ctx, x, y)?;
    q.size(&m)?;
    r.size(&m)?;
    let d = y.norm(&mut m)?;
    if d.is_zero() {
        return Err(EvaluationError::DivisionByZero.into());
    }
    let product = y.mul(&mut m, q)?;
    require(x.sub(&mut m, &product)? == *r)?;
    let residual = r.mul(&mut m, &conjugate(y))?;
    for (a, c) in [(&residual.re, &q.re), (&residual.im, &q.im)] {
        let twice = m.add(a, a)?;
        let abs = if twice < Integer::zero() {
            -twice
        } else {
            twice
        };
        require(abs < d || (abs == d && c.modulo_u32(2) == Some(0)))?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bezout {
    pub gcd: Gaussian,
    pub u: Gaussian,
    pub v: Gaussian,
}

fn extended(m: &mut Meter, x: &Gaussian, y: &Gaussian) -> Result<Bezout, Error> {
    let mut a = Bezout {
        gcd: x.clone(),
        u: z(1, 0),
        v: z(0, 0),
    };
    let mut b = Bezout {
        gcd: y.clone(),
        u: z(0, 0),
        v: z(1, 0),
    };
    while b.gcd != z(0, 0) {
        let (q, gcd) = div_rem(m, &a.gcd, &b.gcd)?;
        let qu = q.mul(m, &b.u)?;
        let qv = q.mul(m, &b.v)?;
        let next = Bezout {
            gcd,
            u: a.u.sub(m, &qu)?,
            v: a.v.sub(m, &qv)?,
        };
        a = b;
        b = next;
    }
    if a.gcd != z(0, 0) {
        for _ in 0..3 {
            if a.gcd.canonical() {
                break;
            }
            a.gcd = a.gcd.rotate();
            a.u = a.u.rotate();
            a.v = a.v.rotate();
        }
    }
    check(m, x, y, &a)?;
    Ok(a)
}

pub fn gcd(ctx: &EvaluationContext, x: &Gaussian, y: &Gaussian) -> Result<Bezout, Error> {
    extended(&mut input(ctx, x, y)?, x, y)
}

fn divisible(m: &mut Meter, a: &Gaussian, d: &Gaussian) -> Result<bool, Error> {
    let norm = d.norm(m)?;
    let t = a.mul(m, &conjugate(d))?;
    Ok(m.divide(&t.re, &norm)?.1.is_zero() && m.divide(&t.im, &norm)?.1.is_zero())
}

fn check(m: &mut Meter, x: &Gaussian, y: &Gaussian, p: &Bezout) -> Result<(), Error> {
    p.gcd.size(m)?;
    p.u.size(m)?;
    p.v.size(m)?;
    let a = x.mul(m, &p.u)?;
    let b = y.mul(m, &p.v)?;
    require(p.gcd.sub(m, &a)? == b)?;
    if p.gcd == z(0, 0) {
        return require(*x == z(0, 0) && *y == z(0, 0));
    }
    require(p.gcd.canonical() && divisible(m, x, &p.gcd)? && divisible(m, y, &p.gcd)?)
}

pub fn verify(
    ctx: &EvaluationContext,
    x: &Gaussian,
    y: &Gaussian,
    p: &Bezout,
) -> Result<(), Error> {
    check(&mut input(ctx, x, y)?, x, y, p)
}

/// Returns a representative modulo y; None proves the gcd is a nonunit.
pub fn inverse(
    ctx: &EvaluationContext,
    x: &Gaussian,
    y: &Gaussian,
) -> Result<Option<Gaussian>, Error> {
    let mut m = input(ctx, x, y)?;
    if *y == z(0, 0) {
        return Err(Error::InvalidModulus);
    }
    let p = extended(&mut m, x, y)?;
    if p.gcd != z(1, 0) {
        return Ok(None);
    }
    let r = div_rem(&mut m, &p.u, y)?.1;
    let product = x.mul(&mut m, &r)?;
    let diff = product.sub(&mut m, &z(1, 0))?;
    require(divisible(&mut m, &diff, y)?)?;
    Ok(Some(r))
}

#[test]
fn units_and_ties() {
    let c = EvaluationContext::default();
    let d = z(1, 1);
    let (q, r) = divide(&c, &z(3, 4), &d).unwrap();
    assert_eq!(q, z(4, 0));
    assert_eq!(r, z(-1, 0));
    verify_division(&c, &z(3, 4), &d, &q, &r).unwrap();
    assert!(verify_division(&c, &z(3, 4), &d, &z(3, 0), &z(0, 1)).is_err());
    assert_eq!(divide(&c, &z(-3, 1), &z(2, 0)).unwrap().0, z(-2, 0));
    assert!(divide(&c, &d, &z(0, 0)).is_err());
    let mut p = gcd(&c, &z(2, 0), &d).unwrap();
    assert_eq!(p.gcd, d);
    p.gcd = p.gcd.rotate();
    assert!(verify(&c, &z(2, 0), &d, &p).is_err());
    assert_eq!(inverse(&c, &z(2, 0), &d), Ok(None));
    assert!(inverse(&c, &z(3, 0), &z(2, 1)).unwrap().is_some());
    assert_eq!(gcd(&c, &z(0, 0), &z(0, 0)).unwrap().gcd, z(0, 0));
}
