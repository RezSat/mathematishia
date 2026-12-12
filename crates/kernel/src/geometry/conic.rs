//! Real affine classification without constructing irrational principal axes.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Circle,
    Ellipse,
    Point,
    Empty,
    Hyperbola,
    CrossingLines,
    Parabola,
    ParallelLines,
    DoubleLine,
    Line,
    Plane,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
    pub kind: Kind,
    /// Hessian determinant 4ac - b².
    pub determinant: Rational,
    /// Unique stationary point and polynomial value there, only in rank two.
    pub stationary: Option<(Point, Rational)>,
}

/// Coefficients in the order x², xy, y², x, y, constant.
pub fn classify(
    ctx: &EvaluationContext,
    coefficients: &[Rational; 6],
) -> Result<Classification, Error> {
    let mut w = WorkBudget::new(ctx.limits());
    check(ctx, &mut w, coefficients)?;
    let [a, b, c, d, e, f] = coefficients;
    let first = [w.add_scalar(a, a)?, b.clone()];
    let second = [b.clone(), w.add_scalar(c, c)?];
    let linear = [d.clone(), e.clone()];
    let determinant = det(&mut w, &first, &second)?;
    let mut stationary = None;
    let kind = if determinant != q(0) {
        let dx = det(&mut w, &second, &linear)?;
        let dy = det(&mut w, &linear, &first)?;
        let h = [
            w.quotient(&dx, &determinant)?,
            w.quotient(&dy, &determinant)?,
        ];
        let hx = dot(&mut w, &first, &h)?;
        let hy = dot(&mut w, &second, &h)?;
        require(hx == -d && hy == -e)?;
        let shift = dot(&mut w, &linear, &h)?;
        let half = w.quotient(&shift, &q(2))?;
        let k = w.add_scalar(f, &half)?;
        // Check translation by evaluating the entire quadratic form.
        let quad = dot(&mut w, &h, &[hx, hy])?;
        let value = w.quotient(&quad, &q(2))?;
        let affine = w.add_scalar(f, &shift)?;
        require(w.add_scalar(&value, &affine)? == k)?;
        stationary = Some((h, k.clone()));
        if sign(&determinant).is_lt() {
            if k == q(0) {
                Kind::CrossingLines
            } else {
                Kind::Hyperbola
            }
        } else if k == q(0) {
            Kind::Point
        } else if sign(a) == sign(&k) {
            Kind::Empty
        } else if a == c && *b == q(0) {
            Kind::Circle
        } else {
            Kind::Ellipse
        }
    } else if *a == q(0) && *c == q(0) {
        require(*b == q(0))?;
        if *d != q(0) || *e != q(0) {
            Kind::Line
        } else if *f == q(0) {
            Kind::Plane
        } else {
            Kind::Empty
        }
    } else {
        let (row, leading, slope) = if *a != q(0) {
            (&first, a, d)
        } else {
            (&second, c, e)
        };
        if det(&mut w, row, &linear)? != q(0) {
            Kind::Parabola
        } else {
            // Null-direction invariance permits restriction to a transverse axis.
            let sq = w.multiply_scalar(slope, slope)?;
            let product = w.multiply_scalar(leading, f)?;
            let four = w.multiply_scalar(&q(4), &product)?;
            match sign(&w.subtract_scalar(&sq, &four)?) {
                Ordering::Less => Kind::Empty,
                Ordering::Equal => Kind::DoubleLine,
                Ordering::Greater => Kind::ParallelLines,
            }
        }
    };
    Ok(Classification {
        kind,
        determinant,
        stationary,
    })
}

#[test]
fn ranks_and_translation() {
    use Kind::*;
    let ctx = EvaluationContext::default();
    for (coeffs, kind) in [
        ([1, 0, 1, -2, 4, 4], Circle),
        ([1, 0, 1, -2, 4, 5], Point),
        ([1, 0, 1, 0, 0, 1], Empty),
        ([1, 0, -1, 0, 0, 0], CrossingLines),
        ([0, 1, 0, 0, 0, -1], Hyperbola),
        ([1, 2, 1, 0, 1, 0], Parabola),
        ([0, 0, 1, 0, 0, -1], ParallelLines),
        ([1, 2, 1, 2, 2, 1], DoubleLine),
        ([0, 0, 0, 0, 1, 0], Line),
        ([0; 6], Plane),
    ] {
        assert_eq!(classify(&ctx, &coeffs.map(q)).unwrap().kind, kind);
    }
}
