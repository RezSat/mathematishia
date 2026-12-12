//! Simple continued fractions and Pell units for 1 < D <= 10^6.
//! For nonsquare D the complete quotients return first at 2 floor(sqrt D).
//! By the continued-fraction theorem for Pell, norm ±1 occurs at
//! convergent indices kL-1, with sign (-1)^(kL). Thus a complete first
//! period, not just a verified norm, is essential to minimality.
use crate::integer_congruence::Meter;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};
use mathema::{Integer, Rational};

const CAP: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidRadicand,
    InvalidCertificate,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub x: Integer,
    pub y: Integer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pell {
    pub floor: u32,
    pub period: Vec<u32>,
    /// All positive solutions of norm +1 are positive powers of this unit.
    pub positive: Unit,
    pub negative: Option<Unit>,
}

fn input(ctx: &EvaluationContext, d: u32) -> Result<(Meter, u32), Error> {
    if d > 1_000_000 {
        return Err(Error::UnsupportedSize);
    }
    let a = d.isqrt();
    if a * a == d {
        return Err(Error::InvalidRadicand);
    }
    let mut m = Meter::new(ctx);
    m.charge(1)?;
    if Integer::from(d).bit_len() > ctx.limits().max_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    m.size(Integer::from(d).bit_len() + 2)?;
    Ok((m, a))
}

fn step(m: &mut Meter, a: &Integer, x: &Integer, y: &Integer) -> Result<Integer, Error> {
    let product = m.mul(a, x)?;
    Ok(m.add(&product, y)?)
}

fn digit(a: u32, period: &[u32], i: usize) -> Integer {
    Integer::from(if i == 0 {
        a
    } else {
        period[(i - 1) % period.len()]
    })
}

pub fn solve(ctx: &EvaluationContext, d: u32) -> Result<Pell, Error> {
    let (mut m, floor) = input(ctx, d)?;
    let mut period = Vec::new();
    let (mut offset, mut denom, mut a) = (0, 1, floor);
    loop {
        if period.len() == CAP {
            return Err(Error::UnsupportedSize);
        }
        m.charge(8)?;
        // Complete quotient bounds: 0 <= offset <= floor, denom <= D,
        // denom*a <= 2*floor. All state arithmetic fits u32.
        offset = denom * a - offset;
        denom = (d - offset * offset) / denom;
        a = (floor + offset) / denom;
        period.push(a);
        if a == 2 * floor {
            break;
        }
    }
    let l = period.len();
    let terms = if l.is_multiple_of(2) { l } else { 2 * l };
    let (mut p, mut q) = (Integer::one(), Integer::zero());
    let (mut r, mut s) = (Integer::zero(), Integer::one());
    let mut negative = None;
    for i in 0..terms {
        let a = digit(floor, &period, i);
        (p, r) = (step(&mut m, &a, &p, &r)?, p);
        (q, s) = (step(&mut m, &a, &q, &s)?, q);
        if i + 1 == l && l != terms {
            negative = Some(Unit {
                x: p.clone(),
                y: q.clone(),
            });
        }
    }
    let result = Pell {
        floor,
        period,
        positive: Unit { x: p, y: q },
        negative,
    };
    check(&mut m, d, floor, &result)?;
    Ok(result)
}

pub fn verify(ctx: &EvaluationContext, d: u32, p: &Pell) -> Result<(), Error> {
    let (mut m, floor) = input(ctx, d)?;
    check(&mut m, d, floor, p)
}

fn check(m: &mut Meter, d: u32, floor: u32, p: &Pell) -> Result<(), Error> {
    let l = p.period.len();
    require(p.floor == floor && (1..=CAP).contains(&l))?;
    let (mut offset, mut denom) = (floor, d - floor * floor);
    for (i, &a) in p.period.iter().enumerate() {
        m.charge(10)?;
        require((1..=2 * floor).contains(&a))?;
        let low = a * denom;
        require(low <= floor + offset && floor + offset < low + denom)?;
        require((i + 1 == l) == (offset == floor && denom == 1))?;
        require(low >= offset)?;
        offset = low - offset;
        let diff = d - offset * offset;
        require(diff.is_multiple_of(denom))?;
        denom = diff / denom;
    }
    require(offset == floor && denom == d - floor * floor)?;
    require(p.negative.is_some() != l.is_multiple_of(2))?;
    for (unit, sign) in [(Some(&p.positive), 1), (p.negative.as_ref(), -1)] {
        let Some(u) = unit else { continue };
        m.size(u.x.bit_len())?;
        m.size(u.y.bit_len())?;
        let terms = if sign == 1 && p.negative.is_some() {
            2 * l
        } else {
            l
        };
        let (mut x, mut y) = (Integer::one(), Integer::zero());
        for i in (0..terms).rev() {
            let a = digit(floor, &p.period, i);
            (x, y) = (step(m, &a, &x, &y)?, x);
        }
        require(x == u.x && y == u.y)?;
        let xx = m.mul(&x, &x)?;
        let yy = m.mul(&y, &y)?;
        let dyy = m.mul(&Integer::from(d), &yy)?;
        require(m.sub(&xx, &dyy)? == Integer::from(sign))?;
    }
    Ok(())
}

/// Canonical finite simple continued fraction, using floor even for
/// negative inputs. Each successive prefix determines one convergent.
pub fn rational(ctx: &EvaluationContext, value: &Rational) -> Result<Vec<Integer>, Error> {
    ctx.check_rational(value)?;
    let mut m = Meter::new(ctx);
    m.size(value.numerator().bit_len())?;
    m.size(value.denominator().bit_len())?;
    let (mut x, mut y) = (value.numerator().clone(), value.denominator().clone());
    let mut digits = Vec::new();
    while !y.is_zero() {
        if digits.len() == CAP {
            return Err(Error::UnsupportedSize);
        }
        let (a, r) = m.divide(&x, &y)?;
        digits.push(a);
        (x, y) = (y, r);
    }
    let (mut p, mut q) = (Integer::one(), Integer::zero());
    for a in digits.iter().rev() {
        (p, q) = (step(&mut m, a, &p, &q)?, p);
    }
    require(&p == value.numerator() && &q == value.denominator())?;
    Ok(digits)
}

#[test]
fn period_and_sign() {
    let c = EvaluationContext::default();
    let unit = |x: i32, y: i32| Unit {
        x: x.into(),
        y: y.into(),
    };
    let a = solve(&c, 2).unwrap();
    assert_eq!(a.positive, unit(3, 2));
    assert_eq!(a.negative, Some(unit(1, 1)));
    let b = solve(&c, 3).unwrap();
    assert_eq!(b.positive, unit(2, 1));
    assert_eq!(b.negative, None);
    let mut p = solve(&c, 13).unwrap();
    assert_eq!(p.positive, unit(649, 180));
    assert_eq!(p.negative, Some(unit(18, 5)));
    p.period.pop();
    assert!(verify(&c, 13, &p).is_err());
    assert_eq!(solve(&c, 4), Err(Error::InvalidRadicand));
    let r = Rational::new((-7).into(), 3.into()).unwrap();
    assert_eq!(rational(&c, &r).unwrap(), [-3, 1, 2].map(Integer::from));
}
