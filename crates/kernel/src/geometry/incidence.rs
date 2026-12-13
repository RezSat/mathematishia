//! Exact incidence in two and three dimensions.
use super::*;

pub mod solid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Circle {
    pub center: Point,
    pub squared_radius: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    /// Points are midpoint ± sqrt(radicand) * direction.
    pub midpoint: Point,
    pub direction: Point,
    pub radicand: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Circular {
    Empty,
    Coincident,
    Tangent(Point),
    Pair(Box<Chord>),
}

impl Circle {
    fn prepare(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        check(ctx, b, &self.center)?;
        check(ctx, b, std::slice::from_ref(&self.squared_radius))?;
        if !sign(&self.squared_radius).is_gt() {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }

    fn validate(&self, b: &mut WorkBudget, result: &Circular) -> Result<(), Error> {
        match result {
            Circular::Tangent(x) => {
                let v = sub(b, x, &self.center)?;
                require(dot(b, &v, &v)? == self.squared_radius)
            }
            Circular::Pair(chord) => {
                let v = sub(b, &chord.midpoint, &self.center)?;
                let u = &chord.direction;
                let uu = dot(b, u, u)?;
                require(uu != q(0) && sign(&chord.radicand).is_gt())?;
                require(dot(b, &v, u)? == q(0))?;
                let offset = b.multiply_scalar(&chord.radicand, &uu)?;
                let base = dot(b, &v, &v)?;
                require(b.add_scalar(&base, &offset)? == self.squared_radius)
            }
            _ => Ok(()),
        }
    }

    fn cut(&self, b: &mut WorkBudget, p: &Point, u: &Point) -> Result<Circular, Error> {
        let norm = dot(b, u, u)?;
        if norm == q(0) {
            return Err(Error::InvalidInput);
        }
        let delta = sub(b, &self.center, p)?;
        let proj = dot(b, &delta, u)?;
        let parameter = b.quotient(&proj, &norm)?;
        let midpoint = at(b, p, u, &parameter)?;
        let v = sub(b, &midpoint, &self.center)?;
        require(dot(b, &v, u)? == q(0))?;
        let distance = dot(b, &v, &v)?;
        let gap = b.subtract_scalar(&self.squared_radius, &distance)?;
        let result = match sign(&gap) {
            Ordering::Less => Circular::Empty,
            Ordering::Equal => Circular::Tangent(midpoint),
            Ordering::Greater => Circular::Pair(Box::new(Chord {
                midpoint,
                direction: u.clone(),
                radicand: b.quotient(&gap, &norm)?,
            })),
        };
        self.validate(b, &result)?;
        Ok(result)
    }

    pub fn line(&self, ctx: &EvaluationContext, p: &Point, u: &Point) -> Result<Circular, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        check(ctx, &mut b, p)?;
        check(ctx, &mut b, u)?;
        self.cut(&mut b, p, u)
    }

    pub fn circle(&self, ctx: &EvaluationContext, other: &Self) -> Result<Circular, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        other.prepare(ctx, &mut b)?;
        if self.center == other.center {
            return Ok(if self.squared_radius == other.squared_radius {
                Circular::Coincident
            } else {
                Circular::Empty
            });
        }
        // Subtracting the two equations forces the point onto this axis.
        let n = sub(&mut b, &other.center, &self.center)?;
        let norm = dot(&mut b, &n, &n)?;
        let diff = b.subtract_scalar(&self.squared_radius, &other.squared_radius)?;
        let rhs = b.add_scalar(&norm, &diff)?;
        let twice = b.add_scalar(&norm, &norm)?;
        let t = b.quotient(&rhs, &twice)?;
        let origin = at(&mut b, &self.center, &n, &t)?;
        let direction = [-&n[1], n[0].clone()];
        let result = self.cut(&mut b, &origin, &direction)?;
        other.validate(&mut b, &result)?;
        Ok(result)
    }
}

/// Cosine is dot / sqrt(norm_product). The determinant gives the signed turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Angle {
    pub dot: Rational,
    pub norm_product: Rational,
    pub determinant: Rational,
}

pub fn angle(ctx: &EvaluationContext, x: &Point, y: &Point) -> Result<Angle, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    check(ctx, &mut b, x)?;
    check(ctx, &mut b, y)?;
    let xx = dot(&mut b, x, x)?;
    let yy = dot(&mut b, y, y)?;
    let norm_product = b.multiply_scalar(&xx, &yy)?;
    if norm_product == q(0) {
        return Err(Error::InvalidInput);
    }
    let determinant = det(&mut b, x, y)?;
    let dot = dot(&mut b, x, y)?;
    let a = b.multiply_scalar(&determinant, &determinant)?;
    let d = b.multiply_scalar(&dot, &dot)?;
    require(b.add_scalar(&a, &d)? == norm_product)?;
    Ok(Angle {
        dot,
        norm_product,
        determinant,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plane {
    pub normal: Spatial,
    pub offset: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Incidence {
    Disjoint,
    Contained,
    Unique(Box<Spatial>, Rational),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Planes {
    Disjoint,
    Coincident,
    Line(Box<Spatial>, Box<Spatial>),
}

fn scalar(b: &mut WorkBudget, u: &Spatial, v: &Spatial) -> Result<Rational, Error> {
    let mut sum = q(0);
    for (x, y) in u.iter().zip(v) {
        let t = b.multiply_scalar(x, y)?;
        sum = b.add_scalar(&sum, &t)?;
    }
    Ok(sum)
}

fn cross(b: &mut WorkBudget, u: &Spatial, v: &Spatial) -> Result<Spatial, Error> {
    let mut result = [q(0), q(0), q(0)];
    for (i, x) in result.iter_mut().enumerate() {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let a = b.multiply_scalar(&u[j], &v[k])?;
        let d = b.multiply_scalar(&u[k], &v[j])?;
        *x = b.subtract_scalar(&a, &d)?;
    }
    Ok(result)
}

impl Plane {
    fn prepare(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        check(ctx, b, &self.normal)?;
        check(ctx, b, std::slice::from_ref(&self.offset))?;
        if self.normal.iter().all(|x| *x == q(0)) {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }

    pub fn squared_distance(
        &self,
        ctx: &EvaluationContext,
        x: &Spatial,
    ) -> Result<Rational, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        check(ctx, &mut b, x)?;
        let h = scalar(&mut b, &self.normal, x)?;
        let delta = b.subtract_scalar(&h, &self.offset)?;
        let sq = b.multiply_scalar(&delta, &delta)?;
        let norm = scalar(&mut b, &self.normal, &self.normal)?;
        Ok(b.quotient(&sq, &norm)?)
    }

    pub fn line(
        &self,
        ctx: &EvaluationContext,
        p: &Spatial,
        u: &Spatial,
    ) -> Result<Incidence, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        check(ctx, &mut b, p)?;
        check(ctx, &mut b, u)?;
        if u.iter().all(|x| *x == q(0)) {
            return Err(Error::InvalidInput);
        }
        let h = scalar(&mut b, &self.normal, p)?;
        let delta = b.subtract_scalar(&self.offset, &h)?;
        let rate = scalar(&mut b, &self.normal, u)?;
        if rate == q(0) {
            return Ok(if delta == q(0) {
                Incidence::Contained
            } else {
                Incidence::Disjoint
            });
        }
        let t = b.quotient(&delta, &rate)?;
        let mut point = p.clone();
        for (x, v) in point.iter_mut().zip(u) {
            let term = b.multiply_scalar(v, &t)?;
            *x = b.add_scalar(x, &term)?;
        }
        require(scalar(&mut b, &self.normal, &point)? == self.offset)?;
        Ok(Incidence::Unique(Box::new(point), t))
    }

    pub fn plane(&self, ctx: &EvaluationContext, other: &Self) -> Result<Planes, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        other.prepare(ctx, &mut b)?;
        let u = cross(&mut b, &self.normal, &other.normal)?;
        let norm = scalar(&mut b, &u, &u)?;
        let mut v = [q(0), q(0), q(0)];
        for (i, slot) in v.iter_mut().enumerate() {
            let a = b.multiply_scalar(&self.offset, &other.normal[i])?;
            let d = b.multiply_scalar(&other.offset, &self.normal[i])?;
            *slot = b.subtract_scalar(&a, &d)?;
        }
        if norm == q(0) {
            return Ok(if v.iter().all(|x| *x == q(0)) {
                Planes::Coincident
            } else {
                Planes::Disjoint
            });
        }
        let mut origin = cross(&mut b, &v, &u)?;
        for x in &mut origin {
            *x = b.quotient(x, &norm)?;
        }
        for plane in [self, other] {
            require(scalar(&mut b, &plane.normal, &origin)? == plane.offset)?;
            require(scalar(&mut b, &plane.normal, &u)? == q(0))?;
        }
        Ok(Planes::Line(Box::new(origin), Box::new(u)))
    }
}

#[test]
fn radical_axis() {
    let ctx = EvaluationContext::default();
    let circle = |x| Circle {
        center: p(x, 0),
        squared_radius: q(1),
    };
    let a = circle(0);
    assert_eq!(a.circle(&ctx, &a), Ok(Circular::Coincident));
    assert_eq!(a.circle(&ctx, &circle(2)), Ok(Circular::Tangent(p(1, 0))));
    assert_eq!(a.circle(&ctx, &circle(3)), Ok(Circular::Empty));
    let Circular::Pair(chord) = a.circle(&ctx, &circle(1)).unwrap() else {
        panic!("two points expected");
    };
    assert_eq!(chord.radicand, Rational::new(3.into(), 4.into()).unwrap());
    assert!(angle(&ctx, &p(0, 0), &p(1, 1)).is_err());
}

#[test]
fn planes() {
    let ctx = EvaluationContext::default();
    let a = Plane {
        normal: [q(0), q(0), q(1)],
        offset: q(2),
    };
    let d = Plane {
        normal: [q(1), q(0), q(0)],
        offset: q(3),
    };
    let x = [q(3), q(0), q(2)];
    let y = [q(0), q(1), q(0)];
    assert_eq!(a.line(&ctx, &x, &y), Ok(Incidence::Contained));
    assert_eq!(a.squared_distance(&ctx, &y), Ok(q(4)));
    assert_eq!(
        a.plane(&ctx, &d),
        Ok(Planes::Line(Box::new(x), Box::new(y)))
    );
}
