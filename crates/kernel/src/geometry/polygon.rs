//! Convex hulls, point location, half-plane clipping and simple polygon ears.
use super::*;

pub mod voronoi;

fn turn(b: &mut WorkBudget, a: &Point, x: &Point, y: &Point) -> Result<Rational, Error> {
    let u = sub(b, x, a)?;
    let v = sub(b, y, a)?;
    det(b, &u, &v)
}

fn order(b: &mut WorkBudget, points: &[Point]) -> Result<Vec<usize>, Error> {
    let n = points.len();
    let mut ids: Vec<_> = (0..n).collect();
    let mut temp = vec![0; n];
    let mut width = 1;
    while width < n {
        b.charge(n as u64)?;
        for start in (0..n).step_by(width * 2) {
            let mid = (start + width).min(n);
            let end = (mid + width).min(n);
            let (mut i, mut j) = (start, mid);
            for slot in &mut temp[start..end] {
                if j == end || (i < mid && cmp(b, &points[ids[i]], &points[ids[j]])?.is_le()) {
                    *slot = ids[i];
                    i += 1;
                } else {
                    *slot = ids[j];
                    j += 1;
                }
            }
        }
        std::mem::swap(&mut temp, &mut ids);
        width *= 2;
    }
    ids.dedup_by_key(|i| &points[*i]);
    Ok(ids)
}

fn chain(
    b: &mut WorkBudget,
    points: &[Point],
    ids: impl Iterator<Item = usize>,
) -> Result<Vec<Point>, Error> {
    let mut side = Vec::new();
    for i in ids {
        let v = &points[i];
        while side.len() >= 2 {
            let n = side.len();
            if sign(&turn(b, &side[n - 2], &side[n - 1], v)?).is_gt() {
                break;
            }
            side.pop();
        }
        side.push(v.clone());
    }
    Ok(side)
}

fn contains(b: &mut WorkBudget, hull: &[Point], p: &Point) -> Result<bool, Error> {
    match hull {
        [] => Ok(false),
        [x] => Ok(x == p),
        [a, d] => on(b, p, a, d),
        _ => {
            for (i, a) in hull.iter().enumerate() {
                let d = &hull[(i + 1) % hull.len()];
                if sign(&turn(b, a, d, p)?).is_lt() {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
}

fn hull_checked(b: &mut WorkBudget, points: &[Point]) -> Result<Vec<Point>, Error> {
    let ids = order(b, points)?;
    let mut result = chain(b, points, ids.iter().copied())?;
    if ids.len() > 1 {
        result.pop();
        let mut top = chain(b, points, ids.iter().rev().copied())?;
        top.pop();
        result.extend(top);
    }
    let n = result.len();
    b.charge((n * points.len()) as u64)?;
    for (i, v) in result.iter().enumerate() {
        require(points.contains(v))?;
        if n >= 3 {
            let t = turn(b, v, &result[(i + 1) % n], &result[(i + 2) % n])?;
            require(sign(&t).is_gt())?;
        }
    }
    for p in points {
        require(contains(b, &result, p)?)?;
    }
    Ok(result)
}

/// CCW extreme vertices starting at the lexicographic minimum.
/// Empty, singleton and collinear sets return zero, one or two points.
pub fn hull(ctx: &EvaluationContext, points: &[Point]) -> Result<Vec<Point>, Error> {
    if points.len() > 256 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    b.charge(1)?;
    for v in points {
        check(ctx, &mut b, v)?;
    }
    hull_checked(&mut b, points)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Outside,
    Boundary,
    Inside,
}

pub fn locate(ctx: &EvaluationContext, vertices: &[Point], p: &Point) -> Result<Location, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    check(ctx, &mut b, p)?;
    measures::area(ctx, &mut b, vertices)?;
    let mut inside = false;
    for (i, a) in vertices.iter().enumerate() {
        let d = &vertices[(i + 1) % vertices.len()];
        if on(&mut b, p, a, d)? {
            return Ok(Location::Boundary);
        }
        let above = sign(&b.subtract_scalar(&a[1], &p[1])?).is_gt();
        let next = sign(&b.subtract_scalar(&d[1], &p[1])?).is_gt();
        // The determinant equals dy times the signed horizontal gap.
        if above != next && sign(&turn(&mut b, a, d, p)?).is_gt() == next {
            inside = !inside;
        }
    }
    Ok(if inside {
        Location::Inside
    } else {
        Location::Outside
    })
}

fn convex(ctx: &EvaluationContext, b: &mut WorkBudget, points: &[Point]) -> Result<(), Error> {
    let n = points.len();
    if n > 64 {
        return Err(Error::UnsupportedSize);
    }
    if !sign(&measures::area(ctx, b, points)?).is_gt() {
        return Err(Error::InvalidInput);
    }
    for (i, p) in points.iter().enumerate() {
        let t = turn(b, p, &points[(i + 1) % n], &points[(i + 2) % n])?;
        if sign(&t).is_lt() {
            return Err(Error::InvalidInput);
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clipping {
    /// Raw polygon after each successive closed half-plane.
    pub stages: Vec<Vec<Point>>,
    /// Canonical extreme points, with the same conventions as hull().
    pub intersection: Vec<Point>,
}

fn append(out: &mut Vec<Point>, p: Point) -> Result<(), Error> {
    if out.last() != Some(&p) {
        if out.len() >= 129 {
            return Err(Error::UnsupportedSize);
        }
        out.push(p);
    }
    Ok(())
}

pub fn clip(
    ctx: &EvaluationContext,
    subject: &[Point],
    window: &[Point],
) -> Result<Clipping, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    convex(ctx, &mut b, subject)?;
    convex(ctx, &mut b, window)?;
    let mut stages: Vec<Vec<Point>> = Vec::with_capacity(window.len());
    for (i, a) in window.iter().enumerate() {
        let d = &window[(i + 1) % window.len()];
        let src = stages.last().map_or(subject, Vec::as_slice);
        let mut out = Vec::new();
        for (j, x) in src.iter().enumerate() {
            let y = &src[(j + 1) % src.len()];
            let sx = turn(&mut b, a, d, x)?;
            let sy = turn(&mut b, a, d, y)?;
            if sign(&sx).is_lt() != sign(&sy).is_lt() {
                let divisor = b.subtract_scalar(&sx, &sy)?;
                let t = b.quotient(&sx, &divisor)?;
                let dir = sub(&mut b, y, x)?;
                let p = at(&mut b, x, &dir, &t)?;
                require(unit(&t) && turn(&mut b, a, d, &p)? == q(0))?;
                append(&mut out, p)?;
            }
            if !sign(&sy).is_lt() {
                append(&mut out, y.clone())?;
            }
        }
        if out.len() > 1 && out.first() == out.last() {
            out.pop();
        }
        if out.len() > 128 {
            return Err(Error::UnsupportedSize);
        }
        for x in &out {
            require(!sign(&turn(&mut b, a, d, x)?).is_lt())?;
        }
        stages.push(out);
    }
    let last = stages.last().ok_or(Error::InvalidCertificate)?;
    let intersection = hull_checked(&mut b, last)?;
    // Independently certify both inclusions: every extreme point is in
    // both inputs, and every possible vertex of the intersection is covered.
    for x in &intersection {
        require(contains(&mut b, subject, x)? && contains(&mut b, window, x)?)?;
    }
    for (one, other) in [(subject, window), (window, subject)] {
        for x in one {
            if contains(&mut b, other, x)? {
                require(contains(&mut b, &intersection, x)?)?;
            }
        }
    }
    for (i, a) in subject.iter().enumerate() {
        let d = &subject[(i + 1) % subject.len()];
        for (j, x) in window.iter().enumerate() {
            let y = &window[(j + 1) % window.len()];
            match segments_checked(&mut b, a, d, x, y)? {
                Segments::Empty => {}
                Segments::Point(v) => require(contains(&mut b, &intersection, &v)?)?,
                Segments::Overlap(u, v) => {
                    require(contains(&mut b, &intersection, &u)?)?;
                    require(contains(&mut b, &intersection, &v)?)?;
                }
            }
        }
    }
    Ok(Clipping {
        stages,
        intersection,
    })
}

#[test]
fn boundary_cases() {
    let c = EvaluationContext::default();
    let x = [p(2, 0), p(0, 0), p(1, 0), p(1, 0)];
    assert_eq!(hull(&c, &x).unwrap(), [p(0, 0), p(2, 0)]);
    let square = |x, y| [p(x, y), p(x + 2, y), p(x + 2, y + 2), p(x, y + 2)];
    let a = square(0, 0);
    assert_eq!(locate(&c, &a, &p(0, 1)), Ok(Location::Boundary));
    assert_eq!(locate(&c, &a, &p(1, 1)), Ok(Location::Inside));
    assert_eq!(locate(&c, &a, &p(-1, 2)), Ok(Location::Outside));
    let cut = |x, y| clip(&c, &a, &square(x, y)).unwrap().intersection;
    assert_eq!(cut(2, 0), [p(2, 0), p(2, 2)]);
    assert_eq!(cut(2, 2), [p(2, 2)]);
    assert!(cut(3, 1).is_empty());
    assert_eq!(cut(0, 0), a);
}

/// Triangles are triples of original vertex IDs, in ear-removal order.
/// Collinear intermediate boundary vertices are omitted before clipping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Triangulation {
    pub boundary: Vec<usize>,
    pub triangles: Vec<[usize; 3]>,
}

fn neighbors(ids: &[usize], i: usize) -> [usize; 3] {
    let n = ids.len();
    [ids[(i + n - 1) % n], ids[i], ids[(i + 1) % n]]
}

fn preprocess(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    v: &[Point],
) -> Result<(Vec<usize>, Rational), Error> {
    let area = measures::area(ctx, b, v)?;
    if !sign(&area).is_gt() {
        return Err(Error::InvalidInput);
    }
    let mut ids: Vec<_> = (0..v.len()).collect();
    let mut i = 0;
    while i < ids.len() && ids.len() > 3 {
        let [a, x, d] = neighbors(&ids, i);
        if on(b, &v[x], &v[a], &v[d])? {
            ids.remove(i);
            i = i.saturating_sub(1);
        } else {
            i += 1;
        }
    }
    Ok((ids, area))
}

fn ear(b: &mut WorkBudget, v: &[Point], ids: &[usize], tri: [usize; 3]) -> Result<bool, Error> {
    let [a, x, d] = tri;
    if !sign(&turn(b, &v[a], &v[x], &v[d])?).is_gt() {
        return Ok(false);
    }
    for &j in ids {
        if !tri.contains(&j)
            && !sign(&turn(b, &v[a], &v[x], &v[j])?).is_lt()
            && !sign(&turn(b, &v[x], &v[d], &v[j])?).is_lt()
            && !sign(&turn(b, &v[d], &v[a], &v[j])?).is_lt()
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn triangulate(ctx: &EvaluationContext, v: &[Point]) -> Result<Triangulation, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let (boundary, area) = preprocess(ctx, &mut b, v)?;
    let mut ids = boundary.clone();
    let mut triangles = Vec::with_capacity(ids.len() - 2);
    while ids.len() >= 3 {
        let mut chosen = None;
        for i in 0..ids.len() {
            let tri = neighbors(&ids, i);
            if ear(&mut b, v, &ids, tri)? {
                chosen = Some((i, tri));
                break;
            }
        }
        let (i, tri) = chosen.ok_or(Error::InvalidCertificate)?;
        triangles.push(tri);
        ids.remove(i);
    }
    let result = Triangulation {
        boundary,
        triangles,
    };
    replay(&mut b, v, &area, &result)?;
    Ok(result)
}

pub fn verify_triangulation(
    ctx: &EvaluationContext,
    v: &[Point],
    result: &Triangulation,
) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let (boundary, area) = preprocess(ctx, &mut b, v)?;
    require(boundary == result.boundary)?;
    replay(&mut b, v, &area, result)
}

fn replay(
    b: &mut WorkBudget,
    v: &[Point],
    area: &Rational,
    result: &Triangulation,
) -> Result<(), Error> {
    let mut ids = result.boundary.clone();
    require(result.triangles.len() == ids.len() - 2)?;
    let mut twice = q(0);
    // Every step replaces two consecutive directed boundary edges by
    // their diagonal. The reverse diagonal occurs in the removed face.
    // A positive empty ear and a non-crossing diagonal split the region
    // into disjoint interiors, so induction certifies coverage.
    for &tri in &result.triangles {
        let [a, x, d] = tri;
        let i = ids
            .iter()
            .position(|&u| u == x)
            .ok_or(Error::InvalidCertificate)?;
        require(neighbors(&ids, i) == tri && ear(b, v, &ids, tri)?)?;
        for (j, &u) in ids.iter().enumerate() {
            let w = ids[(j + 1) % ids.len()];
            if ![u, w].contains(&a) && ![u, w].contains(&d) {
                let cut = segments_checked(b, &v[a], &v[d], &v[u], &v[w])?;
                require(cut == Segments::Empty)?;
            }
        }
        let t = turn(b, &v[a], &v[x], &v[d])?;
        twice = b.add_scalar(&twice, &t)?;
        ids.remove(i);
    }
    require(b.add_scalar(area, area)? == twice)
}

#[test]
fn concave_ears() {
    let ctx = EvaluationContext::default();
    let a = [p(0, 0), p(1, 0), p(4, 0), p(4, 4), p(2, 2), p(0, 4)];
    let mut t = triangulate(&ctx, &a).unwrap();
    assert_eq!(t.boundary, [0, 2, 3, 4, 5]);
    assert_eq!(t.triangles.len(), 3);
    t.triangles[0] = [0, 2, 3];
    assert!(verify_triangulation(&ctx, &a, &t).is_err());
    t.triangles.pop();
    assert!(verify_triangulation(&ctx, &a, &t).is_err());
}
