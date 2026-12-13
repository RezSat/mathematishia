//! Closed nearest-site cells in a convex counterclockwise window.
//! Duplicate sites share one cell. Point and segment cells have zero area.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub indices: Vec<usize>,
    pub vertices: Vec<Point>,
    pub area: Rational,
}

fn distance(b: &mut WorkBudget, x: &Point, y: &Point) -> Result<Rational, Error> {
    let delta = sub(b, x, y)?;
    dot(b, &delta, &delta)
}

// The difference of squared distances is affine, even for exterior sites.
// Thus endpoint signs and one rational interpolation suffice on each edge.
fn bisect(
    b: &mut WorkBudget,
    vertices: &[Point],
    site: &Point,
    rival: &Point,
) -> Result<Vec<Point>, Error> {
    let mut values = Vec::new();
    for v in vertices {
        let first = distance(b, v, site)?;
        let second = distance(b, v, rival)?;
        values.push(b.subtract_scalar(&second, &first)?);
    }
    let mut out = Vec::new();
    for (i, x) in vertices.iter().enumerate() {
        let j = (i + 1) % vertices.len();
        let (u, v) = (&values[i], &values[j]);
        if !sign(u).is_lt() {
            append(&mut out, x.clone())?;
        }
        if sign(u).is_lt() != sign(v).is_lt() {
            let denominator = b.subtract_scalar(u, v)?;
            let t = b.quotient(u, &denominator)?;
            let direction = sub(b, &vertices[j], x)?;
            let cut = at(b, x, &direction, &t)?;
            require(unit(&t) && distance(b, &cut, site)? == distance(b, &cut, rival)?)?;
            append(&mut out, cut)?;
        }
    }
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    if out.len() > 128 {
        return Err(Error::UnsupportedSize);
    }
    Ok(out)
}

/// The half-plane checks certify disjoint interiors for distinct sites.
/// Equality of total area checks coverage independently of clipping order.
pub fn cells(
    ctx: &EvaluationContext,
    sites: &[Point],
    window: &[Point],
) -> Result<Vec<Cell>, Error> {
    if sites.is_empty() {
        return Err(Error::InvalidInput);
    }
    if sites.len() > 64 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    convex(ctx, &mut b, window)?;
    let target = measures::area(ctx, &mut b, window)?;
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, site) in sites.iter().enumerate() {
        check(ctx, &mut b, site)?;
        b.charge(groups.len() as u64)?;
        if let Some(group) = groups.iter_mut().find(|g| sites[g[0]] == *site) {
            group.push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    let unique: Vec<_> = groups.iter().map(|g| &sites[g[0]]).collect();
    let mut cells = Vec::new();
    let mut total = q(0);
    for indices in groups {
        let site = &sites[indices[0]];
        let mut polygon = window.to_vec();
        for &rival in &unique {
            if site != rival {
                polygon = bisect(&mut b, &polygon, site, rival)?;
            }
        }
        let vertices = hull_checked(&mut b, &polygon)?;
        for x in &vertices {
            require(contains(&mut b, window, x)?)?;
            let own = distance(&mut b, x, site)?;
            for rival in &unique {
                let other = distance(&mut b, x, rival)?;
                require(!sign(&b.subtract_scalar(&other, &own)?).is_lt())?;
            }
        }
        let area = if vertices.len() < 3 {
            q(0)
        } else {
            measures::area(ctx, &mut b, &vertices)?
        };
        total = b.add_scalar(&total, &area)?;
        cells.push(Cell {
            indices,
            vertices,
            area,
        });
    }
    require(total == target)?;
    Ok(cells)
}

#[test]
fn grouped_and_exterior_sites() {
    let ctx = EvaluationContext::default();
    let p = |x, y| [q(x), q(y)];
    let window = [p(0, 0), p(2, 0), p(2, 1), p(0, 1)];
    let sites = [p(0, 0), p(2, 0), p(0, 0), p(4, 0)];
    let cells = cells(&ctx, &sites, &window).unwrap();
    assert_eq!(cells[0].indices, [0, 2]);
    assert_eq!(cells[0].area, q(1));
    assert_eq!(cells[1].area, q(1));
    assert!(cells[2].vertices.is_empty());
    let boundary = self::cells(&ctx, &[p(-1, 0), p(1, 0)], &window).unwrap();
    assert_eq!(boundary[0].vertices, [p(0, 0), p(0, 1)]);
}
