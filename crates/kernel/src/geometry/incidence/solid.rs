//! Outward triangular boundaries of convex solids. Each triangle must
//! support the full vertex set and lie strictly beyond the interior point.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solid {
    pub volume: Rational,
    /// Surface area is the sum of the positive square roots of these terms.
    pub squared_face_areas: Vec<Rational>,
}

fn difference(b: &mut WorkBudget, x: &Spatial, y: &Spatial) -> Result<Spatial, Error> {
    Ok([
        b.subtract_scalar(&x[0], &y[0])?,
        b.subtract_scalar(&x[1], &y[1])?,
        b.subtract_scalar(&x[2], &y[2])?,
    ])
}

// In a common supporting plane the two triangles have disjoint interiors
// iff some edge line separates them weakly. Outward orientation makes
// normal cross edge point toward the interior of the owning triangle.
fn separate(
    b: &mut WorkBudget,
    points: &[Spatial],
    normal: &Spatial,
    first: &[usize; 3],
    second: &[usize; 3],
) -> Result<bool, Error> {
    for (owner, other) in [(first, second), (second, first)] {
        for i in 0..3 {
            let x = &points[owner[i]];
            let edge = difference(b, &points[owner[(i + 1) % 3]], x)?;
            let inward = cross(b, normal, &edge)?;
            let mut outside = true;
            for &j in other {
                let delta = difference(b, &points[j], x)?;
                if sign(&scalar(b, &inward, &delta)?).is_gt() {
                    outside = false;
                    break;
                }
            }
            if outside {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn topology(faces: &[[usize; 3]], n: usize) -> Result<(), Error> {
    let mut edges = BTreeMap::new();
    let mut used = vec![false; n];
    for (index, face) in faces.iter().enumerate() {
        for i in 0..3 {
            let u = face[i];
            let v = face[(i + 1) % 3];
            if u >= n || u == v || edges.insert((u, v), index).is_some() {
                return Err(Error::InvalidInput);
            }
            used[u] = true;
        }
    }
    if used.contains(&false) || n + faces.len() != edges.len() / 2 + 2 {
        return Err(Error::InvalidInput);
    }
    let mut visited = vec![false; faces.len()];
    let mut stack = vec![0];
    while let Some(index) = stack.pop() {
        if visited[index] {
            continue;
        }
        visited[index] = true;
        let face = faces[index];
        for i in 0..3 {
            let reverse = (face[(i + 1) % 3], face[i]);
            stack.push(*edges.get(&reverse).ok_or(Error::InvalidInput)?);
        }
    }
    if visited.contains(&false) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

/// Paired opposite edges cancel the oriented boundary. On the connected
/// convex hull surface the covering multiplicity is therefore constant
/// away from edges. Supporting planes and disjoint triangle interiors
/// make that multiplicity one. No nonconvex or open meshes are admitted.
pub fn measure(
    ctx: &EvaluationContext,
    points: &[Spatial],
    faces: &[[usize; 3]],
    interior: &Spatial,
) -> Result<Solid, Error> {
    let n = points.len();
    if n > 128 || faces.len() > 256 {
        return Err(Error::UnsupportedSize);
    }
    if n < 4 || faces.len() < 4 {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    check(ctx, &mut b, interior)?;
    b.charge((n * n + faces.len() * 12) as u64)?;
    for (i, point) in points.iter().enumerate() {
        check(ctx, &mut b, point)?;
        if points[..i].contains(point) {
            return Err(Error::InvalidInput);
        }
    }
    topology(faces, n)?;
    let mut six = q(0);
    let mut origin_sum = q(0);
    let mut squared_face_areas = Vec::new();
    for (index, face) in faces.iter().enumerate() {
        let [x, y, z] = face.map(|i| &points[i]);
        let u = difference(&mut b, y, x)?;
        let v = difference(&mut b, z, x)?;
        let normal = cross(&mut b, &u, &v)?;
        let offset = difference(&mut b, x, interior)?;
        let pyramid = scalar(&mut b, &normal, &offset)?;
        if !sign(&pyramid).is_gt() {
            return Err(Error::InvalidInput);
        }
        let mut coplanar = Vec::new();
        for point in points {
            let delta = difference(&mut b, point, x)?;
            let side = scalar(&mut b, &normal, &delta)?;
            if sign(&side).is_gt() {
                return Err(Error::InvalidInput);
            }
            coplanar.push(side == q(0));
        }
        b.charge(index as u64)?;
        for other in &faces[..index] {
            if other.iter().all(|&i| coplanar[i])
                && !separate(&mut b, points, &normal, face, other)?
            {
                return Err(Error::InvalidInput);
            }
        }
        let squared = scalar(&mut b, &normal, &normal)?;
        squared_face_areas.push(b.quotient(&squared, &q(4))?);
        six = b.add_scalar(&six, &pyramid)?;
        let term = measures::triple(&mut b, &[x.clone(), y.clone(), z.clone()])?;
        origin_sum = b.add_scalar(&origin_sum, &term)?;
    }
    require(six == origin_sum)?;
    Ok(Solid {
        volume: b.quotient(&six, &q(6))?,
        squared_face_areas,
    })
}

#[test]
fn closed_orientation_and_flat_facets() {
    let ctx = EvaluationContext::default();
    let p = |i: i32| [q(i & 1), q((i >> 1) & 1), q(i >> 2)];
    let points: Vec<_> = (0..8).map(p).collect();
    let center = std::array::from_fn(|_| Rational::new(1.into(), 2.into()).unwrap());
    let mut faces = Vec::new();
    for i in 0..3 {
        let u = 1 << ((i + 1) % 3);
        let v = 1 << ((i + 2) % 3);
        let w = 1 << i;
        faces.extend([
            [0, v, u],
            [u, v, u + v],
            [w, w + u, w + v],
            [w + u, 7, w + v],
        ]);
    }
    let cube = measure(&ctx, &points, &faces, &center).unwrap();
    assert_eq!(cube.volume, q(1));
    assert!(measure(&ctx, &points, &faces[1..], &center).is_err());
    faces[0].swap(1, 2);
    assert!(measure(&ctx, &points, &faces, &center).is_err());
    let tetra = [p(0), p(1), p(2), p(4)];
    let triangles = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let inside = std::array::from_fn(|_| Rational::new(1.into(), 4.into()).unwrap());
    let solid = measure(&ctx, &tetra, &triangles, &inside).unwrap();
    assert_eq!(solid.volume, Rational::new(1.into(), 6.into()).unwrap());
}
