//! Exact affine maps, reflections and rotations. Matrices are row-major.
use super::*;

pub mod metric;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Affine<const N: usize> {
    pub matrix: [[Rational; N]; N],
    pub shift: [Rational; N],
}

impl<const N: usize> Affine<N> {
    fn prepare(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        if !(2..=3).contains(&N) {
            return Err(Error::UnsupportedSize);
        }
        check(ctx, b, &self.shift)?;
        for row in &self.matrix {
            check(ctx, b, row)?;
        }
        Ok(())
    }

    fn map(&self, b: &mut WorkBudget, x: &[Rational; N]) -> Result<[Rational; N], Error> {
        let mut result = self.shift.clone();
        for (y, row) in result.iter_mut().zip(&self.matrix) {
            for (a, v) in row.iter().zip(x) {
                let product = b.multiply_scalar(a, v)?;
                *y = b.add_scalar(y, &product)?;
            }
        }
        Ok(result)
    }

    pub fn apply(
        &self,
        ctx: &EvaluationContext,
        x: &[Rational; N],
    ) -> Result<[Rational; N], Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        check(ctx, &mut b, x)?;
        self.map(&mut b, x)
    }

    /// Apply inner first, then self.
    pub fn compose(&self, ctx: &EvaluationContext, inner: &Self) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        inner.prepare(ctx, &mut b)?;
        let shift = self.map(&mut b, &inner.shift)?;
        let mut matrix = std::array::from_fn(|_| std::array::from_fn(|_| q(0)));
        for (i, row) in matrix.iter_mut().enumerate() {
            for (j, value) in row.iter_mut().enumerate() {
                for (a, right) in self.matrix[i].iter().zip(&inner.matrix) {
                    let term = b.multiply_scalar(a, &right[j])?;
                    *value = b.add_scalar(value, &term)?;
                }
            }
        }
        let result = Self { matrix, shift };
        for i in 0..N {
            let mut x = std::array::from_fn(|_| q(0));
            x[i] = q(1);
            let mid = inner.map(&mut b, &x)?;
            require(result.map(&mut b, &x)? == self.map(&mut b, &mid)?)?;
        }
        Ok(result)
    }
}

impl Affine<2> {
    /// Signed area of the image. A singular map has collapsed area zero.
    pub fn image_area(
        &self,
        ctx: &EvaluationContext,
        vertices: &[Point],
    ) -> Result<Rational, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        let area = measures::area(ctx, &mut b, vertices)?;
        let determinant = det(&mut b, &self.matrix[0], &self.matrix[1])?;
        let scaled = b.multiply_scalar(&area, &determinant)?;
        let mut twice = q(0);
        let image = vertices
            .iter()
            .map(|x| self.map(&mut b, x))
            .collect::<Result<Vec<_>, _>>()?;
        for (i, a) in image.iter().enumerate() {
            let cross = det(&mut b, a, &image[(i + 1) % image.len()])?;
            twice = b.add_scalar(&twice, &cross)?;
        }
        require(b.add_scalar(&scaled, &scaled)? == twice)?;
        Ok(scaled)
    }
}

impl Affine<3> {
    pub fn image_volume(
        &self,
        ctx: &EvaluationContext,
        vertices: &[Spatial; 4],
    ) -> Result<Rational, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        let volume = measures::volume(ctx, &mut b, vertices)?;
        let determinant = measures::triple(&mut b, &self.matrix)?;
        let scaled = b.multiply_scalar(&volume, &determinant)?;
        let mut image = vertices.clone();
        for v in &mut image {
            *v = self.map(&mut b, v)?;
        }
        require(measures::volume(ctx, &mut b, &image)? == scaled)?;
        Ok(if sign(&scaled).is_lt() {
            -scaled
        } else {
            scaled
        })
    }
}

/// Reflect a point in the line or plane normal · x = d.
pub fn reflect<const N: usize>(
    ctx: &EvaluationContext,
    point: &[Rational; N],
    normal: &[Rational; N],
    d: &Rational,
) -> Result<[Rational; N], Error> {
    if !(2..=3).contains(&N) {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    check(ctx, &mut b, point)?;
    check(ctx, &mut b, normal)?;
    check(ctx, &mut b, std::slice::from_ref(d))?;
    let mut norm = q(0);
    for x in normal {
        let sq = b.multiply_scalar(x, x)?;
        norm = b.add_scalar(&norm, &sq)?;
    }
    if norm == q(0) {
        return Err(Error::InvalidInput);
    }
    let mut result = point.clone();
    let mut image = point.clone();
    for pass in 0..2 {
        let mut offset = -d;
        for (a, x) in normal.iter().zip(&result) {
            let term = b.multiply_scalar(a, x)?;
            offset = b.add_scalar(&offset, &term)?;
        }
        let twice = b.add_scalar(&offset, &offset)?;
        let scale = b.quotient(&twice, &norm)?;
        for (x, a) in result.iter_mut().zip(normal) {
            let term = b.multiply_scalar(a, &scale)?;
            *x = b.subtract_scalar(x, &term)?;
        }
        if pass == 0 {
            image = result.clone();
            let mut midpoint = q(0);
            for ((x, y), a) in point.iter().zip(&image).zip(normal) {
                let sum = b.add_scalar(x, y)?;
                let term = b.multiply_scalar(&sum, a)?;
                midpoint = b.add_scalar(&midpoint, &term)?;
            }
            require(midpoint == b.add_scalar(d, d)?)?;
        }
    }
    require(result == *point)?;
    Ok(image)
}

pub fn rotate(
    ctx: &EvaluationContext,
    point: &Point,
    center: &Point,
    cosine_sine: &Point,
) -> Result<Point, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    for a in [point, center, cosine_sine] {
        check(ctx, &mut b, a)?;
    }
    let [c, s] = cosine_sine;
    let first = [c.clone(), -s];
    let second = [s.clone(), c.clone()];
    if det(&mut b, &first, &second)? != q(1) {
        return Err(Error::InvalidInput);
    }
    let x = sub(&mut b, point, center)?;
    let y = [dot(&mut b, &first, &x)?, dot(&mut b, &second, &x)?];
    require(dot(&mut b, &x, &x)? == dot(&mut b, &y, &y)?)?;
    at(&mut b, center, &y, &q(1))
}

#[test]
fn exact_maps() {
    let ctx = EvaluationContext::default();
    let x = p(2, 3);
    assert_eq!(reflect(&ctx, &x, &p(1, 0), &q(1)), Ok(p(0, 3)));
    assert_eq!(rotate(&ctx, &p(1, 0), &p(0, 0), &p(0, 1)), Ok(p(0, 1)));
    assert!(rotate(&ctx, &x, &x, &p(1, 1)).is_err());
    let map = Affine {
        matrix: [p(2, 0), p(0, -3)],
        shift: p(4, 7),
    };
    let square = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
    assert_eq!(map.image_area(&ctx, &square), Ok(q(-6)));
    let twice = map.compose(&ctx, &map).unwrap();
    assert_eq!(twice.apply(&ctx, &x), Ok(p(20, 13)));
}
