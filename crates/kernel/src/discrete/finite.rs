//! Exhaustive finite table algebra. Rings need not have a unit.
use super::group::{Witness, checked};
use super::*;

type Table = [Vec<usize>];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RingFailure {
    Addition(Witness),
    NonCommutativeAddition(usize, usize),
    ProductOutOfRange(usize, usize),
    ProductAssociation(usize, usize, usize),
    LeftDistribution(usize, usize, usize),
    RightDistribution(usize, usize, usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldFailure {
    ZeroRing,
    NoUnit,
    NonCommutative(usize, usize),
    NonUnit(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub zero: usize,
    pub negatives: Vec<usize>,
    pub unit: Option<usize>,
    /// For a field, inverses indexed by element, with None only at zero.
    pub field: Result<Vec<Option<usize>>, FieldFailure>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Classification {
    NotRing(RingFailure),
    Ring(Ring),
}

fn field(m: &Table, zero: usize, unit: Option<usize>) -> Result<Vec<Option<usize>>, FieldFailure> {
    if m.len() == 1 {
        return Err(FieldFailure::ZeroRing);
    }
    let one = unit.ok_or(FieldFailure::NoUnit)?;
    let mut inverses = vec![None; m.len()];
    for (i, row) in m.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if x != m[j][i] {
                return Err(FieldFailure::NonCommutative(i, j));
            }
        }
        if i != zero {
            let j = row
                .iter()
                .position(|&x| x == one)
                .ok_or(FieldFailure::NonUnit(i))?;
            inverses[i] = Some(j);
        }
    }
    Ok(inverses)
}

pub fn ring(ctx: &EvaluationContext, a: &Table, m: &Table) -> Result<Classification, Error> {
    use Classification::NotRing;
    use RingFailure::*;
    let n = a.len();
    if n > 32 {
        return Err(Error::UnsupportedSize);
    }
    if m.len() != n || m.iter().any(|r| r.len() != n) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let addition = checked(&mut b, a)?;
    let Witness::Group(zero, negatives) = addition else {
        return Ok(NotRing(Addition(addition)));
    };
    b.charge((n * n * (3 * n + 6)) as u64)?;
    for i in 0..n {
        for j in 0..n {
            if a[i][j] != a[j][i] {
                return Ok(NotRing(NonCommutativeAddition(i, j)));
            }
            if m[i][j] >= n {
                return Ok(NotRing(ProductOutOfRange(i, j)));
            }
        }
    }
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                if m[m[i][j]][k] != m[i][m[j][k]] {
                    return Ok(NotRing(ProductAssociation(i, j, k)));
                }
                if m[i][a[j][k]] != a[m[i][j]][m[i][k]] {
                    return Ok(NotRing(LeftDistribution(i, j, k)));
                }
                if m[a[i][j]][k] != a[m[i][k]][m[j][k]] {
                    return Ok(NotRing(RightDistribution(i, j, k)));
                }
            }
        }
    }
    let unit = (0..n).find(|&i| (0..n).all(|x| m[i][x] == x && m[x][i] == x));
    let field = field(m, zero, unit);
    if let Ok(inverses) = &field {
        let one = unit.ok_or(Error::InvalidCertificate)?;
        require(one != zero)?;
        for (i, inverse) in inverses.iter().enumerate() {
            if let Some(j) = *inverse {
                require(i != zero && j != zero && m[i][j] == one && m[j][i] == one)?;
            } else {
                require(i == zero)?;
            }
        }
    }
    Ok(Classification::Ring(Ring {
        zero,
        negatives,
        unit,
        field,
    }))
}

fn group_info(b: &mut WorkBudget, t: &Table) -> Result<(usize, Vec<usize>), Error> {
    match checked(b, t)? {
        Witness::Group(e, inv) => Ok((e, inv)),
        _ => Err(Error::InvalidInput),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cosets {
    pub left: Vec<Vec<usize>>,
    /// Present precisely when H is normal. The entries are coset IDs.
    pub quotient: Option<Vec<Vec<usize>>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subgroup {
    NotClosed { a: usize, b: usize, product: usize },
    Valid(Cosets),
}

pub fn subgroup(ctx: &EvaluationContext, t: &Table, h: &[usize]) -> Result<Subgroup, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let (e, inv) = group_info(&mut b, t)?;
    let n = t.len();
    if h.is_empty() || h.len() > n {
        return Err(Error::InvalidInput);
    }
    b.charge((n * n * (n + 10)) as u64)?;
    let mut member = vec![false; n];
    for &x in h {
        if x >= n || member[x] {
            return Err(Error::InvalidInput);
        }
        member[x] = true;
    }
    for &a in h {
        for &d in h {
            let product = t[a][inv[d]];
            if !member[product] {
                return Ok(Subgroup::NotClosed { a, b: d, product });
            }
        }
    }
    require(member[e])?;
    let mut ids = vec![n; n];
    let mut left = Vec::new();
    for g in 0..n {
        if ids[g] != n {
            continue;
        }
        let mut row = Vec::new();
        for &x in h {
            let y = t[g][x];
            require(ids[y] == n)?;
            ids[y] = left.len();
            row.push(y);
        }
        row.sort_unstable();
        left.push(row);
    }
    require(!ids.contains(&n) && left.len() * h.len() == n)?;
    let mut normal = true;
    for g in 0..n {
        for &x in h {
            require(ids[t[g][x]] == ids[g])?;
            // H g is included in g H iff equal, by cancellation.
            normal &= ids[t[x][g]] == ids[g];
        }
    }
    let quotient = if normal {
        let mut table = vec![vec![0; left.len()]; left.len()];
        for (i, a) in left.iter().enumerate() {
            for (j, d) in left.iter().enumerate() {
                table[i][j] = ids[t[a[0]][d[0]]];
            }
        }
        for (i, row) in t.iter().enumerate() {
            for (j, &x) in row.iter().enumerate() {
                require(table[ids[i]][ids[j]] == ids[x])?;
            }
        }
        group_info(&mut b, &table)?;
        Some(table)
    } else {
        None
    };
    Ok(Subgroup::Valid(Cosets { left, quotient }))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Homomorphism {
    Failure(usize, usize),
    Valid {
        kernel: Vec<usize>,
        image: Vec<usize>,
    },
}

pub fn homomorphism(
    ctx: &EvaluationContext,
    from: &Table,
    to: &Table,
    map: &[usize],
) -> Result<Homomorphism, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let (e, _) = group_info(&mut b, from)?;
    let (f, _) = group_info(&mut b, to)?;
    if map.len() != from.len() || map.iter().any(|&x| x >= to.len()) {
        return Err(Error::InvalidInput);
    }
    b.charge((from.len().pow(2) + 4 * map.len()) as u64)?;
    let mut kernel = Vec::new();
    let mut image = Vec::new();
    let mut sizes = vec![0; to.len()];
    for (i, &x) in map.iter().enumerate() {
        for (j, &y) in map.iter().enumerate() {
            if map[from[i][j]] != to[x][y] {
                return Ok(Homomorphism::Failure(i, j));
            }
        }
        if x == f {
            kernel.push(i);
        }
        if sizes[x] == 0 {
            image.push(x);
        }
        sizes[x] += 1;
    }
    require(map[e] == f && image.iter().all(|&x| sizes[x] == kernel.len()))?;
    Ok(Homomorphism::Valid { kernel, image })
}

#[test]
fn finite_structures() {
    let ctx = EvaluationContext::default();
    let table = |n: usize, op: fn(usize, usize) -> usize| -> Vec<Vec<usize>> {
        (0..n)
            .map(|i| (0..n).map(|j| op(i, j) % n).collect())
            .collect()
    };
    let add = |n| table(n, |a, b| a + b);
    for n in [1, 4, 5] {
        let m = table(n, |a, b| a * b);
        let Classification::Ring(r) = ring(&ctx, &add(n), &m).unwrap() else {
            panic!("expected a ring");
        };
        assert_eq!(r.field.is_ok(), n == 5);
    }
    let g = add(6);
    let Subgroup::Valid(c) = subgroup(&ctx, &g, &[0, 3]).unwrap() else {
        panic!("expected subgroup");
    };
    assert_eq!(c.quotient, Some(add(3)));
    let bad = subgroup(&ctx, &g, &[0, 2]).unwrap();
    assert!(matches!(bad, Subgroup::NotClosed { .. }));
    let h = homomorphism(&ctx, &g, &add(3), &[0, 1, 2, 0, 1, 2]).unwrap();
    let Homomorphism::Valid { kernel, .. } = h else {
        panic!("expected homomorphism");
    };
    assert_eq!(kernel, [0, 3]);
    assert!(subgroup(&ctx, &g, &[0, 0]).is_err());
}
