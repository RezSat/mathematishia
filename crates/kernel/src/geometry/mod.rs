//! Exact rational geometry. Every operation shares its caller's budget
//! across coordinate arithmetic, degeneracy tests and witness checks.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};
use mathema::{Integer, Rational};
use std::cmp::Ordering;

pub mod conic;
pub mod incidence;
pub mod measures;
pub mod polygon;
pub mod transform;

pub type Point = [Rational; 2];
pub type Spatial = [Rational; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    UnsupportedSize,
    InvalidCertificate,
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

fn q(n: i32) -> Rational {
    Rational::from(Integer::from(n))
}

fn sign(x: &Rational) -> Ordering {
    x.numerator().cmp(&Integer::zero())
}

fn check(ctx: &EvaluationContext, b: &mut WorkBudget, xs: &[Rational]) -> Result<(), Error> {
    for x in xs {
        ctx.check_rational(x)?;
        b.add_scalar(&q(0), x)?;
    }
    Ok(())
}

fn sub(b: &mut WorkBudget, x: &Point, y: &Point) -> Result<Point, Error> {
    Ok([
        b.subtract_scalar(&x[0], &y[0])?,
        b.subtract_scalar(&x[1], &y[1])?,
    ])
}

fn det(b: &mut WorkBudget, x: &Point, y: &Point) -> Result<Rational, Error> {
    let a = b.multiply_scalar(&x[0], &y[1])?;
    let d = b.multiply_scalar(&x[1], &y[0])?;
    Ok(b.subtract_scalar(&a, &d)?)
}

fn dot(b: &mut WorkBudget, x: &Point, y: &Point) -> Result<Rational, Error> {
    let a = b.multiply_scalar(&x[0], &y[0])?;
    let d = b.multiply_scalar(&x[1], &y[1])?;
    Ok(b.add_scalar(&a, &d)?)
}

fn at(b: &mut WorkBudget, p: &Point, u: &Point, t: &Rational) -> Result<Point, Error> {
    let x = b.multiply_scalar(&u[0], t)?;
    let y = b.multiply_scalar(&u[1], t)?;
    Ok([b.add_scalar(&p[0], &x)?, b.add_scalar(&p[1], &y)?])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lines {
    Parallel,
    Coincident,
    Unique {
        point: Box<Point>,
        first: Rational,
        second: Rational,
    },
}

/// Intersection of p+t*u and r+s*v, with nonzero directions.
pub fn lines(
    ctx: &EvaluationContext,
    p: &Point,
    u: &Point,
    r: &Point,
    v: &Point,
) -> Result<Lines, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    for a in [p, u, r, v] {
        check(ctx, &mut b, a)?;
    }
    if *u == [q(0), q(0)] || *v == [q(0), q(0)] {
        return Err(Error::InvalidInput);
    }
    intersect(&mut b, p, u, r, v)
}

fn intersect(
    b: &mut WorkBudget,
    p: &Point,
    u: &Point,
    r: &Point,
    v: &Point,
) -> Result<Lines, Error> {
    let d = det(b, u, v)?;
    let delta = sub(b, r, p)?;
    let dt = det(b, &delta, v)?;
    let ds = det(b, &delta, u)?;
    if d == q(0) {
        require((ds == q(0)) == (dt == q(0)))?;
        return Ok(if ds == q(0) {
            Lines::Coincident
        } else {
            Lines::Parallel
        });
    }
    let first = b.quotient(&dt, &d)?;
    let second = b.quotient(&ds, &d)?;
    let point = at(b, p, u, &first)?;
    require(point == at(b, r, v, &second)?)?;
    Ok(Lines::Unique {
        point: Box::new(point),
        first,
        second,
    })
}

pub fn orientation(
    ctx: &EvaluationContext,
    a: &Point,
    b: &Point,
    c: &Point,
) -> Result<Ordering, Error> {
    let mut budget = WorkBudget::new(ctx.limits());
    for x in [a, b, c] {
        check(ctx, &mut budget, x)?;
    }
    let u = sub(&mut budget, b, a)?;
    let v = sub(&mut budget, c, a)?;
    Ok(sign(&det(&mut budget, &u, &v)?))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segments {
    Empty,
    Point(Point),
    /// Endpoints in increasing lexicographic order.
    Overlap(Point, Point),
}

fn on(b: &mut WorkBudget, x: &Point, p: &Point, r: &Point) -> Result<bool, Error> {
    let a = sub(b, x, p)?;
    let d = sub(b, x, r)?;
    Ok(det(b, &a, &d)? == q(0) && sign(&dot(b, &a, &d)?) != Ordering::Greater)
}

fn cmp(b: &mut WorkBudget, x: &Point, y: &Point) -> Result<Ordering, Error> {
    let d = sub(b, x, y)?;
    Ok(sign(&d[0]).then(sign(&d[1])))
}

fn unit(x: &Rational) -> bool {
    sign(x) != Ordering::Less && x.numerator() <= x.denominator()
}

fn segments_checked(
    b: &mut WorkBudget,
    p: &Point,
    end: &Point,
    r: &Point,
    last: &Point,
) -> Result<Segments, Error> {
    if p == end || r == last {
        let (x, a, d) = if p == end { (p, r, last) } else { (r, p, end) };
        return Ok(if on(b, x, a, d)? {
            Segments::Point(x.clone())
        } else {
            Segments::Empty
        });
    }
    let u = sub(b, end, p)?;
    let v = sub(b, last, r)?;
    match intersect(b, p, &u, r, &v)? {
        Lines::Parallel => Ok(Segments::Empty),
        Lines::Unique {
            point,
            first,
            second,
        } => {
            let inside = unit(&first) && unit(&second);
            require(inside == (on(b, &point, p, end)? && on(b, &point, r, last)?))?;
            Ok(if inside {
                Segments::Point(*point)
            } else {
                Segments::Empty
            })
        }
        Lines::Coincident => {
            // Every endpoint of the intersection must be one of the four
            // original endpoints. This includes vertical and reversed edges.
            let mut common = Vec::new();
            for x in [p, end, r, last] {
                if on(b, x, p, end)? && on(b, x, r, last)? && !common.contains(&x) {
                    common.push(x);
                }
            }
            match common.as_slice() {
                [] => Ok(Segments::Empty),
                [x] => Ok(Segments::Point((*x).clone())),
                [x, y] => {
                    let (a, d) = if cmp(b, x, y)?.is_gt() {
                        (y, x)
                    } else {
                        (x, y)
                    };
                    Ok(Segments::Overlap((*a).clone(), (*d).clone()))
                }
                _ => Err(Error::InvalidCertificate),
            }
        }
    }
}

pub fn segments(
    ctx: &EvaluationContext,
    a: &Point,
    b: &Point,
    c: &Point,
    d: &Point,
) -> Result<Segments, Error> {
    let mut budget = WorkBudget::new(ctx.limits());
    for x in [a, b, c, d] {
        check(ctx, &mut budget, x)?;
    }
    segments_checked(&mut budget, a, b, c, d)
}

#[cfg(test)]
fn p(x: i32, y: i32) -> Point {
    [q(x), q(y)]
}

#[test]
fn intersections() {
    let c = EvaluationContext::default();
    let a = p(0, 0);
    let d = p(2, 2);
    let meet = |x: Point, y: Point| segments(&c, &a, &d, &x, &y);
    assert_eq!(meet(p(0, 2), p(2, 0)), Ok(Segments::Point(p(1, 1))));
    assert_eq!(
        meet(p(3, 3), p(1, 1)),
        Ok(Segments::Overlap(p(1, 1), d.clone()))
    );
    assert_eq!(meet(p(3, 3), p(3, 3)), Ok(Segments::Empty));
    assert_eq!(meet(p(2, 2), p(2, 2)), Ok(Segments::Point(d.clone())));
    assert_eq!(lines(&c, &a, &d, &p(1, 0), &d), Ok(Lines::Parallel));
    assert!(lines(&c, &a, &a, &d, &d).is_err());
}
