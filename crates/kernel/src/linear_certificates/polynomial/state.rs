//! Continuous-time x' = Ax + Bu, y = Cx + Du. Zero initial state for
//! transfer functions. All matrices have at most four rows and columns.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Realization {
    /// Columns of B, AB, ... stored as rows for the rank certificate.
    pub reachability_transpose: Vec<Vec<Rational>>,
    pub reachability_rank: Rank,
    pub observability: Vec<Vec<Rational>>,
    pub observability_rank: Rank,
    /// G(s) = numerators / characteristic. No pole cancellation is used
    /// to infer internal stability. A sufficient causal ROC is to the
    /// right of every zero of the characteristic polynomial.
    pub numerators: Matrix,
    pub characteristic: Poly,
    pub internally_stable: bool,
}

fn constant(x: &Rational) -> Poly {
    Poly::new(vec![x.clone()])
}

fn lift(rows: &[Vec<Rational>]) -> Matrix {
    rows.iter()
        .map(|r| r.iter().map(constant).collect())
        .collect()
}

fn transpose(rows: &[Vec<Rational>]) -> Rows {
    (0..rows[0].len())
        .map(|j| rows.iter().map(|row| row[j].clone()).collect())
        .collect()
}

fn krylov(b: &mut WorkBudget, a: &[Vec<Rational>], seeds: Rows) -> Result<(Rows, Rank), Error> {
    let mut block = seeds;
    let mut rows = Vec::new();
    for k in 0..a.len() {
        if k > 0 {
            for row in &mut block {
                *row = apply(b, a, row)?;
            }
        }
        rows.extend(block.iter().cloned());
    }
    let rank = solve_rows(b, &rows, &vec![q(0); rows.len()])?.rank;
    Ok((rows, rank))
}

// Strict Routh-Hurwitz criterion for a real monic polynomial. The first
// two rows begin with a1,a3,... and a0,a2,... in descending notation.
// A vanishing leading minor also rules out strict left-half-plane stability.
fn hurwitz(b: &mut WorkBudget, characteristic: &Poly, n: usize) -> Result<bool, Error> {
    let c = characteristic.coefficients();
    require(c.len() == n + 1 && c[n] == q(1))?;
    for size in 1..=n {
        let mut matrix = vec![vec![Poly::zero(); size]; size];
        for (i, row) in matrix.iter_mut().enumerate() {
            for (j, slot) in row.iter_mut().enumerate() {
                if let Some(index) = (n + i).checked_sub(2 * j + 1)
                    && index <= n
                {
                    *slot = constant(&c[index]);
                }
            }
        }
        let det = determinant_checked(b, &matrix)?;
        if det.is_zero() || det.coefficients()[0].numerator() < &Integer::zero() {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn analyze(
    ctx: &EvaluationContext,
    a: &[Vec<Rational>],
    input: &[Vec<Rational>],
    output: &[Vec<Rational>],
    direct: &[Vec<Rational>],
) -> Result<Realization, Error> {
    let n = a.len();
    let m = input.first().map_or(0, Vec::len);
    let p = output.len();
    if n > 4 || m > 4 || p > 4 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let shapes = [(a, n, n), (input, n, m), (output, p, n), (direct, p, m)];
    for (data, height, width) in shapes {
        if width == 0 || data.len() != height || data.iter().any(|r| r.len() != width) {
            return Err(Error::InvalidInput);
        }
        for row in data {
            admit(ctx, &mut b, row)?;
        }
    }
    let (reachability_transpose, reachability_rank) = krylov(&mut b, a, transpose(input))?;
    let (observability, observability_rank) = krylov(&mut b, &transpose(a), output.to_vec())?;
    let mut pencil = lift(a);
    for (i, row) in pencil.iter_mut().enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            let s = Poly::new(vec![q(0), q(usize::from(i == j))]);
            *entry = b.subtract(&s, entry)?;
        }
    }
    shape(ctx, &mut b, &pencil)?;
    let inverse = inverse_with_budget(&mut b, &pencil)?;
    let characteristic = inverse.determinant;
    let internally_stable = hurwitz(&mut b, &characteristic, n)?;
    let states = product(&mut b, &inverse.adjugate, &lift(input))?;
    let residual = product(&mut b, &pencil, &states)?;
    for (row, source) in residual.iter().zip(input) {
        for (entry, x) in row.iter().zip(source) {
            require(*entry == b.multiply(&characteristic, &constant(x))?)?;
        }
    }
    let mut numerators = product(&mut b, &lift(output), &states)?;
    for (row, feed) in numerators.iter_mut().zip(direct) {
        for (entry, x) in row.iter_mut().zip(feed) {
            let term = b.multiply(&characteristic, &constant(x))?;
            *entry = b.add(entry, &term)?;
        }
    }
    Ok(Realization {
        reachability_transpose,
        reachability_rank,
        observability,
        observability_rank,
        numerators,
        characteristic,
        internally_stable,
    })
}

#[test]
fn hidden_unstable_mode_and_full_krylov_rank() {
    let ctx = EvaluationContext::default();
    let input = [vec![q(1)], vec![q(0)]];
    let output = [vec![q(1), q(0)]];
    let direct = [vec![q(0)]];
    let a = [vec![-q(1), q(0)], vec![q(0), q(1)]];
    let hidden = analyze(&ctx, &a, &input, &output, &direct).unwrap();
    assert!(!hidden.internally_stable);
    assert_eq!(hidden.reachability_rank.rows.len(), 1);
    assert_eq!(hidden.numerators[0][0].coefficients(), &[-q(1), q(1)]);
    let coupled = [vec![-q(1), q(1)], vec![-q(1), -q(1)]];
    let full = analyze(&ctx, &coupled, &input, &output, &direct).unwrap();
    assert!(full.internally_stable);
    assert_eq!(full.reachability_rank.rows.len(), 2);
    assert_eq!(full.observability_rank.rows.len(), 2);
}
