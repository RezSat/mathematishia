//! Integral Smith reduction and certified integer and modular solution sets.
use crate::bareiss::{Error, exact, integer_det, require};
use crate::integer_congruence::{Meter, generate_bezout};
use crate::{EvaluationContext, EvaluationError, IntegerCongruenceError, ResourceLimitKind};
use mathema::Integer;

pub mod ideals;

pub type Matrix = Vec<Vec<Integer>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Smith {
    pub left: Matrix,
    pub diagonal: Matrix,
    pub right: Matrix,
}

fn identity(n: usize) -> Matrix {
    let mut a = vec![vec![Integer::zero(); n]; n];
    for (i, row) in a.iter_mut().enumerate() {
        row[i] = Integer::one();
    }
    a
}

fn admit(ctx: &EvaluationContext, m: &Meter, x: &Integer) -> Result<(), Error> {
    if x.bit_len() > ctx.limits().max_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    m.size(x.bit_len())?;
    Ok(())
}

fn prepare(ctx: &EvaluationContext, a: &Matrix) -> Result<Meter, Error> {
    let cols = a.first().map_or(0, Vec::len);
    if a.len() > 8 || cols > 8 {
        return Err(Error::UnsupportedSize);
    }
    if cols == 0 || a.iter().any(|r| r.len() != cols) {
        return Err(Error::InvalidInput);
    }
    let mut m = Meter::new(ctx);
    m.charge((a.len() * cols) as u64)?;
    for x in a.iter().flatten() {
        admit(ctx, &m, x)?;
    }
    Ok(m)
}

fn abs(x: &Integer) -> Integer {
    if x < &Integer::zero() { -x } else { x.clone() }
}

fn operation(m: &mut Meter, count: &mut usize) -> Result<(), Error> {
    if *count >= 4096 {
        return Err(Error::UnsupportedSize);
    }
    *count += 1;
    m.charge(1)?;
    Ok(())
}

fn swap(a: &mut Matrix, cols: bool, i: usize, j: usize) {
    if cols {
        for row in a {
            row.swap(i, j);
        }
    } else {
        a.swap(i, j);
    }
}

// target <- target - factor * source
fn shear(
    m: &mut Meter,
    a: &mut Matrix,
    cols: bool,
    target: usize,
    source: usize,
    factor: &Integer,
) -> Result<(), Error> {
    if cols {
        for row in a {
            let term = m.mul(factor, &row[source])?;
            row[target] = m.sub(&row[target], &term)?;
        }
    } else {
        let source = a[source].clone();
        for (x, y) in a[target].iter_mut().zip(&source) {
            let term = m.mul(factor, y)?;
            *x = m.sub(x, &term)?;
        }
    }
    Ok(())
}

fn reduce(m: &mut Meter, a: &Matrix) -> Result<Smith, Error> {
    let (rows, cols) = (a.len(), a[0].len());
    let mut d = a.clone();
    let mut u = identity(rows);
    let mut v = identity(cols);
    let mut count = 0;
    for k in 0..rows.min(cols) {
        m.charge((rows * cols) as u64)?;
        let mut pivot = None;
        for (i, row) in d.iter().enumerate().skip(k) {
            for (j, x) in row.iter().enumerate().skip(k) {
                if x.is_zero() {
                    continue;
                }
                let size = abs(x);
                if pivot.as_ref().is_none_or(|(_, _, best)| &size < best) {
                    pivot = Some((i, j, size));
                }
            }
        }
        let Some((i, j, _)) = pivot else { break };
        for (column, index, transform) in [(false, i, &mut u), (true, j, &mut v)] {
            if k != index {
                operation(m, &mut count)?;
                swap(&mut d, column, k, index);
                swap(transform, column, k, index);
            }
        }
        'pivot: loop {
            for (column, len, transform) in [(false, rows, &mut u), (true, cols, &mut v)] {
                for i in k + 1..len {
                    let x = if column { &d[k][i] } else { &d[i][k] };
                    if x.is_zero() {
                        continue;
                    }
                    let (factor, rem) = m.divide(x, &d[k][k])?;
                    operation(m, &mut count)?;
                    shear(m, &mut d, column, i, k, &factor)?;
                    shear(m, transform, column, i, k, &factor)?;
                    if !rem.is_zero() {
                        // A nonzero Euclidean remainder strictly lowers |pivot|.
                        operation(m, &mut count)?;
                        swap(&mut d, column, i, k);
                        swap(transform, column, i, k);
                        continue 'pivot;
                    }
                }
            }
            // Zero pivot row/column off the diagonal. If the pivot fails
            // to divide the trailing block, expose that entry in its row.
            let mut bad = None;
            for (i, row) in d.iter().enumerate().skip(k + 1) {
                for x in row.iter().skip(k + 1) {
                    if !m.divide(x, &d[k][k])?.1.is_zero() {
                        bad = Some(i);
                        break;
                    }
                }
                if bad.is_some() {
                    break;
                }
            }
            let Some(i) = bad else { break };
            operation(m, &mut count)?;
            shear(m, &mut d, false, k, i, &Integer::one())?;
            shear(m, &mut u, false, k, i, &Integer::one())?;
        }
        if d[k][k] < Integer::zero() {
            operation(m, &mut count)?;
            for x in d[k].iter_mut().chain(&mut u[k]) {
                *x = -&*x;
            }
        }
    }
    let s = Smith {
        left: u,
        diagonal: d,
        right: v,
    };
    check(m, a, &s)?;
    Ok(s)
}

fn dot<'a>(
    m: &mut Meter,
    x: &[Integer],
    y: impl Iterator<Item = &'a Integer>,
) -> Result<Integer, Error> {
    let mut sum = Integer::zero();
    for (u, v) in x.iter().zip(y) {
        let term = m.mul(u, v)?;
        sum = m.add(&sum, &term)?;
    }
    Ok(sum)
}

fn product(m: &mut Meter, a: &Matrix, b: &Matrix) -> Result<Matrix, Error> {
    a.iter()
        .map(|row| {
            (0..b[0].len())
                .map(|j| dot(m, row, b.iter().map(|r| &r[j])))
                .collect()
        })
        .collect()
}

fn check(m: &mut Meter, a: &Matrix, s: &Smith) -> Result<(), Error> {
    let (rows, cols) = (a.len(), a[0].len());
    for (matrix, h, w) in [
        (&s.left, rows, rows),
        (&s.right, cols, cols),
        (&s.diagonal, rows, cols),
    ] {
        require(matrix.len() == h && matrix.iter().all(|r| r.len() == w))?;
        for x in matrix.iter().flatten() {
            m.size(x.bit_len())?;
        }
    }
    for matrix in [&s.left, &s.right] {
        require(abs(&integer_det(m, matrix.clone())?).is_one())?;
    }
    let ua = product(m, &s.left, a)?;
    require(product(m, &ua, &s.right)? == s.diagonal)?;
    let mut prior = Integer::one();
    for (i, row) in s.diagonal.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            if i != j || prior.is_zero() {
                require(x.is_zero())?;
            } else {
                require(x >= &Integer::zero() && m.divide(x, &prior)?.1.is_zero())?;
                prior = x.clone();
            }
        }
    }
    Ok(())
}

pub fn normal_form(ctx: &EvaluationContext, a: &Matrix) -> Result<Smith, Error> {
    reduce(&mut prepare(ctx, a)?, a)
}

pub fn verify(ctx: &EvaluationContext, a: &Matrix, s: &Smith) -> Result<(), Error> {
    check(&mut prepare(ctx, a)?, a, s)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub direction: Vec<Integer>,
    /// None means arbitrary integer. Otherwise 0 <= t < order.
    pub order: Option<Integer>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Solutions {
    /// In transformed row i the divisor fails to divide (U b)_i.
    /// A zero divisor denotes the impossible equality 0 = nonzero.
    Inconsistent { row: usize, divisor: Integer },
    Family {
        particular: Vec<Integer>,
        parameters: Vec<Parameter>,
        /// Exact finite count, or None for an infinite family.
        count: Option<Integer>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    pub smith: Smith,
    pub solutions: Solutions,
}

fn residue(m: &mut Meter, x: Integer, modulus: Option<&Integer>) -> Result<Integer, Error> {
    match modulus {
        Some(n) => Ok(m.divide(&x, n)?.1),
        None => Ok(x),
    }
}

fn modular_base(
    m: &mut Meter,
    d: &Integer,
    rhs: &Integer,
    g: &Integer,
    step: &Integer,
) -> Result<Integer, Error> {
    if step.is_one() {
        return Ok(Integer::zero());
    }
    let unit = exact(m, d, g)?;
    let target = exact(m, rhs, g)?;
    let proof = generate_bezout(&unit, step, 4096, m).map_err(|e| match e {
        IntegerCongruenceError::Evaluation(e) => Error::Evaluation(e),
        _ => Error::InvalidCertificate,
    })?;
    let product = m.mul(&unit, &proof.u)?;
    require(m.divide(&product, step)?.1.is_one())?;
    let scaled = m.mul(&target, &proof.u)?;
    Ok(m.divide(&scaled, step)?.1)
}

/// Solve Ax=b over the integers or modulo a supplied integer >= 2.
/// Parameter coordinates are independent because V is unimodular.
pub fn solve(
    ctx: &EvaluationContext,
    a: &Matrix,
    rhs: &[Integer],
    modulus: Option<&Integer>,
) -> Result<System, Error> {
    let mut m = prepare(ctx, a)?;
    if rhs.len() != a.len() {
        return Err(Error::InvalidInput);
    }
    for x in rhs {
        admit(ctx, &m, x)?;
    }
    if let Some(n) = modulus {
        admit(ctx, &m, n)?;
        if *n <= Integer::one() {
            return Err(Error::InvalidInput);
        }
        if n.bit_len() > 128 {
            return Err(Error::UnsupportedSize);
        }
    }
    let smith = reduce(&mut m, a)?;
    let cols = a[0].len();
    let zero = Integer::zero();
    let mut z = vec![zero.clone(); cols];
    let mut parameters = Vec::new();
    let mut count = Some(Integer::one());
    for i in 0..cols.max(a.len()) {
        let c = if i < a.len() {
            dot(&mut m, &smith.left[i], rhs.iter())?
        } else {
            zero.clone()
        };
        let d = smith
            .diagonal
            .get(i)
            .and_then(|r| r.get(i))
            .unwrap_or(&zero);
        let divisor = match modulus {
            Some(n) => m.gcd(d, n)?,
            None => d.clone(),
        };
        let impossible = if divisor.is_zero() {
            !c.is_zero()
        } else {
            !m.divide(&c, &divisor)?.1.is_zero()
        };
        if impossible {
            return Ok(System {
                smith,
                solutions: Solutions::Inconsistent { row: i, divisor },
            });
        }
        let Some(slot) = z.get_mut(i) else { continue };
        let (step, order) = if let Some(n) = modulus {
            let step = exact(&mut m, n, &divisor)?;
            *slot = modular_base(&mut m, d, &c, &divisor, &step)?;
            if divisor.is_one() {
                continue;
            }
            if let Some(current) = &count {
                count = Some(m.mul(current, &divisor)?);
            }
            (step, Some(divisor))
        } else if d.is_zero() {
            count = None;
            (Integer::one(), None)
        } else {
            *slot = exact(&mut m, &c, d)?;
            continue;
        };
        let mut direction = Vec::new();
        for row in &smith.right {
            let x = m.mul(&row[i], &step)?;
            direction.push(residue(&mut m, x, modulus)?);
        }
        parameters.push(Parameter { direction, order });
    }
    let mut particular = Vec::new();
    for row in &smith.right {
        let x = dot(&mut m, row, z.iter())?;
        particular.push(residue(&mut m, x, modulus)?);
    }
    for (row, target) in a.iter().zip(rhs) {
        let value = dot(&mut m, row, particular.iter())?;
        let diff = m.sub(&value, target)?;
        require(residue(&mut m, diff, modulus)?.is_zero())?;
        for parameter in &parameters {
            let term = dot(&mut m, row, parameter.direction.iter())?;
            require(residue(&mut m, term, modulus)?.is_zero())?;
        }
    }
    Ok(System {
        smith,
        solutions: Solutions::Family {
            particular,
            parameters,
            count,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(rows: &[[i32; 2]]) -> Matrix {
        rows.iter().map(|r| r.map(Integer::from).to_vec()).collect()
    }

    #[test]
    fn divisibility_and_unimodularity() {
        let ctx = EvaluationContext::default();
        let a = matrix(&[[2, 0], [0, 3]]);
        let mut s = normal_form(&ctx, &a).unwrap();
        assert_eq!(s.diagonal, matrix(&[[1, 0], [0, 6]]));
        s.right[0].fill(Integer::zero());
        assert!(verify(&ctx, &a, &s).is_err());
        let b = matrix(&[[2, 4], [6, 8]]);
        let form = normal_form(&ctx, &b).unwrap();
        assert_eq!(form.diagonal, matrix(&[[2, 0], [0, 4]]));
        let mut limits = ctx.limits();
        limits.max_work_units = 1;
        assert!(normal_form(&EvaluationContext::new(limits), &a).is_err());
    }

    #[test]
    fn rectangular() {
        let ctx = EvaluationContext::default();
        let a = matrix(&[[2, 4]]);
        let yes = solve(&ctx, &a, &[6.into()], None).unwrap();
        let Solutions::Family {
            particular,
            parameters,
            count,
        } = yes.solutions
        else {
            panic!("expected an affine family");
        };
        assert_eq!(count, None);
        assert_eq!(particular, [Integer::from(3), Integer::zero()]);
        assert_eq!(parameters.len(), 1);
        assert_eq!(parameters[0].direction, [Integer::from(-2), Integer::one()]);
        let no = solve(&ctx, &a, &[1.into()], None).unwrap();
        assert!(matches!(no.solutions, Solutions::Inconsistent { .. }));
        let tall = vec![vec![Integer::one()], vec![Integer::zero()]];
        let no = solve(&ctx, &tall, &[0.into(), 1.into()], Some(&6.into())).unwrap();
        assert!(matches!(no.solutions, Solutions::Inconsistent { .. }));
    }

    #[test]
    fn exhaust_small_composite_moduli() {
        let ctx = EvaluationContext::default();
        for rows in [
            [[2, 0], [0, 3]],
            [[0, 0], [0, 0]],
            [[-2, 4], [1, -2]],
            [[3, 5], [2, 7]],
        ] {
            for n in [4, 6, 9] {
                for rhs in [[0, 0], [1, 3], [4, -2]] {
                    let a = matrix(&rows);
                    let b = rhs.map(Integer::from);
                    let system = solve(&ctx, &a, &b, Some(&n.into())).unwrap();
                    let mut expected = 0;
                    for x in 0..n {
                        for y in 0..n {
                            if rows
                                .iter()
                                .zip(rhs)
                                .all(|(r, v)| (r[0] * x + r[1] * y - v) % n == 0)
                            {
                                expected += 1;
                            }
                        }
                    }
                    match system.solutions {
                        Solutions::Family { count, .. } => assert_eq!(count, Some(expected.into())),
                        Solutions::Inconsistent { .. } => assert_eq!(expected, 0),
                    }
                }
            }
        }
    }
}
