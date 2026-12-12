//! Signed polygon area, tetrahedral volume and SSS triangle witnesses.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Triangle {
    pub semiperimeter: Rational,
    /// The area is the positive square root of this rational.
    pub area_squared: Rational,
    /// Opposite the corresponding input side, in the same order.
    pub cosines: [Rational; 3],
}

pub fn triangle(ctx: &EvaluationContext, sides: &Spatial) -> Result<Triangle, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    check(ctx, &mut b, sides)?;
    let mut sum = q(0);
    for x in sides {
        if !sign(x).is_gt() {
            return Err(Error::InvalidInput);
        }
        sum = b.add_scalar(&sum, x)?;
    }
    let semiperimeter = b.quotient(&sum, &q(2))?;
    let mut area_squared = semiperimeter.clone();
    for x in sides {
        let term = b.subtract_scalar(&semiperimeter, x)?;
        if !sign(&term).is_gt() {
            return Err(Error::InvalidInput);
        }
        area_squared = b.multiply_scalar(&area_squared, &term)?;
    }
    let mut cosines = [q(0), q(0), q(0)];
    let four_area = b.multiply_scalar(&q(4), &area_squared)?;
    for (i, cosine) in cosines.iter_mut().enumerate() {
        let a = &sides[i];
        let u = &sides[(i + 1) % 3];
        let v = &sides[(i + 2) % 3];
        let aa = b.multiply_scalar(a, a)?;
        let uu = b.multiply_scalar(u, u)?;
        let vv = b.multiply_scalar(v, v)?;
        let uv = b.multiply_scalar(u, v)?;
        let sum = b.add_scalar(&uu, &vv)?;
        let numerator = b.subtract_scalar(&sum, &aa)?;
        let divisor = b.add_scalar(&uv, &uv)?;
        *cosine = b.quotient(&numerator, &divisor)?;
        let cc = b.multiply_scalar(cosine, cosine)?;
        let ss = b.subtract_scalar(&q(1), &cc)?;
        let prod = b.multiply_scalar(&uu, &vv)?;
        require(sign(&ss).is_gt() && b.multiply_scalar(&prod, &ss)? == four_area)?;
    }
    Ok(Triangle {
        semiperimeter,
        area_squared,
        cosines,
    })
}

/// Simple cyclic polygon, without a repeated closing vertex.
/// Positive area means counterclockwise orientation.
pub fn signed_area(ctx: &EvaluationContext, vertices: &[Point]) -> Result<Rational, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    area(ctx, &mut b, vertices)
}

pub(super) fn area(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    vertices: &[Point],
) -> Result<Rational, Error> {
    let n = vertices.len();
    if n > 128 {
        return Err(Error::UnsupportedSize);
    }
    if n < 3 {
        return Err(Error::InvalidInput);
    }
    for (i, v) in vertices.iter().enumerate() {
        check(ctx, b, v)?;
        if v == &vertices[(i + 1) % n] {
            return Err(Error::InvalidInput);
        }
    }
    let (mut twice, mut fan) = (q(0), q(0));
    for (i, a) in vertices.iter().enumerate() {
        let end = &vertices[(i + 1) % n];
        for j in i + 1..n {
            let c = &vertices[j];
            let d = &vertices[(j + 1) % n];
            let adjacent = i + 1 == j || (i == 0 && j == n - 1);
            match segments_checked(b, a, end, c, d)? {
                Segments::Point(_) if adjacent => {}
                Segments::Empty if !adjacent => {}
                _ => return Err(Error::InvalidInput),
            }
        }
        let cross = det(b, a, end)?;
        twice = b.add_scalar(&twice, &cross)?;
        let u = sub(b, a, &vertices[0])?;
        let v = sub(b, end, &vertices[0])?;
        let term = det(b, &u, &v)?;
        fan = b.add_scalar(&fan, &term)?;
    }
    require(twice == fan && twice != q(0))?;
    Ok(b.quotient(&twice, &q(2))?)
}

pub(super) fn triple(b: &mut WorkBudget, rows: &[Spatial; 3]) -> Result<Rational, Error> {
    let mut answer = q(0);
    for i in 0..3 {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let a = b.multiply_scalar(&rows[1][j], &rows[2][k])?;
        let d = b.multiply_scalar(&rows[1][k], &rows[2][j])?;
        let minor = b.subtract_scalar(&a, &d)?;
        let term = b.multiply_scalar(&rows[0][i], &minor)?;
        answer = b.add_scalar(&answer, &term)?;
    }
    Ok(answer)
}

pub fn tetrahedron(ctx: &EvaluationContext, vertices: &[Spatial; 4]) -> Result<Rational, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let signed = volume(ctx, &mut b, vertices)?;
    Ok(if sign(&signed).is_lt() {
        -signed
    } else {
        signed
    })
}

pub(super) fn volume(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    vertices: &[Spatial; 4],
) -> Result<Rational, Error> {
    for v in vertices {
        check(ctx, b, v)?;
    }
    let mut rows = std::array::from_fn(|_| [q(0), q(0), q(0)]);
    for (i, row) in rows.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            *slot = b.subtract_scalar(&vertices[i + 1][j], &vertices[0][j])?;
        }
    }
    let d = triple(b, &rows)?;
    let transpose = std::array::from_fn(|i| std::array::from_fn(|j| rows[j][i].clone()));
    require(triple(b, &transpose)? == d)?;
    Ok(b.quotient(&d, &q(6))?)
}

#[test]
fn measures() {
    let c = EvaluationContext::default();
    let t = triangle(&c, &[q(3), q(4), q(5)]).unwrap();
    assert_eq!(t.area_squared, q(36));
    assert_eq!(t.cosines[2], q(0));
    assert!(triangle(&c, &[q(1), q(2), q(3)]).is_err());
    let mut square = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
    assert_eq!(signed_area(&c, &square), Ok(q(1)));
    square.reverse();
    assert_eq!(signed_area(&c, &square), Ok(q(-1)));
    square.swap(1, 2);
    assert!(signed_area(&c, &square).is_err());
    let t = [[0; 3], [1, 0, 0], [0, 1, 0], [0, 0, 1]].map(|v| v.map(q));
    assert_eq!(
        tetrahedron(&c, &t).unwrap(),
        Rational::new(1.into(), 6.into()).unwrap()
    );
}
