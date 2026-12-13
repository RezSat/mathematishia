//! Short Weierstrass curves. Rational group arithmetic and exhaustive
//! counts for small prime fields are separate operations.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, is_small_prime};
use mathema::{Integer, Rational};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    SingularCurve,
    OffCurve,
    InvalidField,
    InvalidCertificate,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(e: EvaluationError) -> Self {
        Self::Evaluation(e)
    }
}

fn q(x: i32) -> Rational {
    Rational::from(Integer::from(x))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Point {
    Infinity,
    Affine { x: Rational, y: Rational },
}

impl Point {
    fn negative(&self) -> Self {
        match self {
            Self::Infinity => Self::Infinity,
            Self::Affine { x, y } => Self::Affine {
                x: x.clone(),
                y: -y,
            },
        }
    }
}

pub struct Curve {
    pub a: Rational,
    pub b: Rational,
}

impl Curve {
    fn prepare(&self, ctx: &EvaluationContext) -> Result<WorkBudget, Error> {
        ctx.check_rational(&self.a)?;
        ctx.check_rational(&self.b)?;
        let mut b = WorkBudget::new(ctx.limits());
        let aa = b.multiply_scalar(&self.a, &self.a)?;
        let cube = b.multiply_scalar(&aa, &self.a)?;
        let bb = b.multiply_scalar(&self.b, &self.b)?;
        let first = b.multiply_scalar(&q(4), &cube)?;
        let second = b.multiply_scalar(&q(27), &bb)?;
        if b.add_scalar(&first, &second)? == q(0) {
            return Err(Error::SingularCurve);
        }
        Ok(b)
    }

    fn on_curve(&self, b: &mut WorkBudget, point: &Point) -> Result<bool, Error> {
        let Point::Affine { x, y } = point else {
            return Ok(true);
        };
        let square = b.multiply_scalar(x, x)?;
        let sum = b.add_scalar(&square, &self.a)?;
        let product = b.multiply_scalar(&sum, x)?;
        let rhs = b.add_scalar(&product, &self.b)?;
        Ok(b.multiply_scalar(y, y)? == rhs)
    }

    fn admit(
        &self,
        ctx: &EvaluationContext,
        b: &mut WorkBudget,
        point: &Point,
    ) -> Result<(), Error> {
        if let Point::Affine { x, y } = point {
            ctx.check_rational(x)?;
            ctx.check_rational(y)?;
        }
        if !self.on_curve(b, point)? {
            return Err(Error::OffCurve);
        }
        Ok(())
    }

    fn sum(&self, b: &mut WorkBudget, left: &Point, right: &Point) -> Result<Point, Error> {
        b.charge(1)?;
        let Point::Affine { x, y } = left else {
            return Ok(right.clone());
        };
        let Point::Affine { x: u, y: v } = right else {
            return Ok(left.clone());
        };
        let (rise, run) = if x == u {
            if b.add_scalar(y, v)? == q(0) {
                return Ok(Point::Infinity);
            }
            let xx = b.multiply_scalar(x, x)?;
            let triple = b.multiply_scalar(&q(3), &xx)?;
            (b.add_scalar(&triple, &self.a)?, b.add_scalar(y, y)?)
        } else {
            (b.subtract_scalar(v, y)?, b.subtract_scalar(u, x)?)
        };
        let slope = b.quotient(&rise, &run)?;
        let square = b.multiply_scalar(&slope, &slope)?;
        let pair = b.add_scalar(x, u)?;
        let third = b.subtract_scalar(&square, &pair)?;
        let difference = b.subtract_scalar(x, &third)?;
        let offset = b.multiply_scalar(&slope, &difference)?;
        let result = Point::Affine {
            x: third,
            y: b.subtract_scalar(&offset, y)?,
        };
        if b.multiply_scalar(&slope, &run)? != rise || !self.on_curve(b, &result)? {
            return Err(Error::InvalidCertificate);
        }
        Ok(result)
    }

    pub fn add(
        &self,
        ctx: &EvaluationContext,
        left: &Point,
        right: &Point,
    ) -> Result<Point, Error> {
        let mut b = self.prepare(ctx)?;
        self.admit(ctx, &mut b, left)?;
        self.admit(ctx, &mut b, right)?;
        self.sum(&mut b, left, right)
    }

    /// Signed double-and-add. Even a zero multiplier requires a valid point.
    pub fn scale(
        &self,
        ctx: &EvaluationContext,
        point: &Point,
        scalar: i128,
    ) -> Result<Point, Error> {
        let mut b = self.prepare(ctx)?;
        self.admit(ctx, &mut b, point)?;
        let mut k = scalar.unsigned_abs();
        let mut base = if scalar < 0 {
            point.negative()
        } else {
            point.clone()
        };
        let mut result = Point::Infinity;
        while k != 0 {
            if k & 1 == 1 {
                result = self.sum(&mut b, &result, &base)?;
            }
            k >>= 1;
            if k > 0 {
                base = self.sum(&mut b, &base, &base)?;
            }
        }
        Ok(result)
    }
}

/// Include infinity. Tabulate the multiplicity of each square residue
/// instead of assuming two square roots at zero. All products fit u64
/// since the shared verified small-prime domain ends at 251.
pub fn count(ctx: &EvaluationContext, prime: u32, a: u32, b: u32) -> Result<u32, Error> {
    if prime <= 3 || !is_small_prime(prime) || a >= prime || b >= prime {
        return Err(Error::InvalidField);
    }
    let (p, a, b) = (u64::from(prime), u64::from(a), u64::from(b));
    let mut work = WorkBudget::new(ctx.limits());
    work.charge(12 * p + 32)?;
    ctx.check_rational(&q(prime as i32))?;
    if (4 * a * a * a + 27 * b * b).is_multiple_of(p) {
        return Err(Error::SingularCurve);
    }
    let mut roots = vec![0u32; p as usize];
    for y in 0..p {
        roots[(y * y % p) as usize] += 1;
    }
    let mut result = 1;
    for x in 0..p {
        let value = (x * x * x + a * x + b) % p;
        result += roots[value as usize];
    }
    if result.abs_diff(prime + 1).pow(2) > 4 * prime {
        return Err(Error::InvalidCertificate);
    }
    ctx.check_rational(&q(result as i32))?;
    Ok(result)
}

#[test]
fn torsion_vertical_tangents_and_invalid_points() {
    let ctx = EvaluationContext::default();
    let e = Curve { a: q(0), b: q(1) };
    let p = Point::Affine { x: q(0), y: q(1) };
    let double = e.add(&ctx, &p, &p).unwrap();
    assert_eq!(double, p.negative());
    assert_eq!(e.scale(&ctx, &p, -1), Ok(double));
    assert_eq!(e.scale(&ctx, &p, 3), Ok(Point::Infinity));
    let zero = Point::Affine { x: q(0), y: q(0) };
    assert_eq!(e.scale(&ctx, &zero, 0), Err(Error::OffCurve));
    let other = Curve { a: q(-1), b: q(0) };
    assert_eq!(other.add(&ctx, &zero, &zero), Ok(Point::Infinity));
    assert_eq!(count(&ctx, 5, 0, 1), Ok(6));
    assert_eq!(count(&ctx, 5, 0, 0), Err(Error::SingularCurve));
    assert_eq!(count(&ctx, 9, 1, 1), Err(Error::InvalidField));
}
