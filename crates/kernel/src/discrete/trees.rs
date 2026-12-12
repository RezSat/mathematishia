//! Kirchhoff's theorem for undirected nonnegative weighted multigraphs.
//! Delete the final vertex. By Cauchy-Binet each maximal incidence minor
//! contributes its squared determinant times the selected edge weights.
//! A cycle gives dependent columns, and leaf expansion gives ±1 on a tree.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof {
    Disconnected(Vec<bool>),
    /// Unit lower triangular L and strictly positive D for the minor L D L^T.
    Factor {
        lower: Vec<Vec<Rational>>,
        diagonal: Vec<Rational>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeSum {
    pub total: Rational,
    pub proof: Proof,
}

type Matrix = Vec<Vec<Rational>>;

fn one() -> Rational {
    Rational::from(Integer::from(1))
}

fn minor(ctx: &EvaluationContext, n: usize, edges: &[Edge]) -> Result<(WorkBudget, Matrix), Error> {
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    let mut b = weighted(ctx, n, edges, (16, 512), false)?;
    b.charge((n * n + edges.len()) as u64)?;
    let mut a = vec![vec![zero(); n - 1]; n - 1];
    for e in edges {
        if e.from == e.to {
            return Err(Error::InvalidInput);
        }
        for (u, v) in [(e.from, e.to), (e.to, e.from)] {
            if u < n - 1 {
                a[u][u] = b.add_scalar(&a[u][u], &e.weight)?;
                if v < n - 1 {
                    a[u][v] = b.subtract_scalar(&a[u][v], &e.weight)?;
                }
            }
        }
    }
    Ok((b, a))
}

/// Integer multiplicities count individual trees. Fractional weights
/// yield a sum of products, not a cardinality. Zero edges carry no mass.
pub fn spanning_sum(ctx: &EvaluationContext, n: usize, edges: &[Edge]) -> Result<TreeSum, Error> {
    let (mut b, a) = minor(ctx, n, edges)?;
    b.charge((n * (n + edges.len())) as u64)?;
    let mut seen = vec![false; n];
    seen[0] = true;
    for _ in 1..n {
        for e in edges {
            if !e.weight.numerator().is_zero() && (seen[e.from] || seen[e.to]) {
                seen[e.from] = true;
                seen[e.to] = true;
            }
        }
    }
    let result = if seen.contains(&false) {
        TreeSum {
            total: zero(),
            proof: Proof::Disconnected(seen),
        }
    } else {
        factor(&mut b, a.clone())?
    };
    validate(&mut b, &a, edges, &result)?;
    Ok(result)
}

fn factor(b: &mut WorkBudget, mut a: Matrix) -> Result<TreeSum, Error> {
    let n = a.len();
    let mut lower = vec![vec![zero(); n]; n];
    let mut diagonal = Vec::new();
    let mut total = one();
    // Connected positive support makes the grounded Laplacian positive
    // definite by the sum-of-squared-differences quadratic form.
    for k in 0..n {
        let pivot = a[k][k].clone();
        require(pivot.numerator() > &Integer::zero())?;
        total = b.multiply_scalar(&total, &pivot)?;
        lower[k][k] = one();
        let (prior, tail) = a.split_at_mut(k + 1);
        for (i, row) in tail.iter_mut().enumerate() {
            let l = b.quotient(&row[k], &pivot)?;
            for (x, y) in row.iter_mut().zip(&prior[k]).skip(k + 1) {
                let term = b.multiply_scalar(&l, y)?;
                *x = b.subtract_scalar(x, &term)?;
            }
            lower[k + 1 + i][k] = l;
        }
        diagonal.push(pivot);
    }
    Ok(TreeSum {
        total,
        proof: Proof::Factor { lower, diagonal },
    })
}

pub fn verify(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    result: &TreeSum,
) -> Result<(), Error> {
    let (mut b, a) = minor(ctx, n, edges)?;
    validate(&mut b, &a, edges, result)
}

fn validate(b: &mut WorkBudget, a: &Matrix, edges: &[Edge], result: &TreeSum) -> Result<(), Error> {
    let n = a.len();
    b.add_scalar(&zero(), &result.total)?;
    match &result.proof {
        Proof::Disconnected(side) => {
            require(side.len() == n + 1 && side.contains(&true) && side.contains(&false))?;
            for e in edges {
                require(side[e.from] == side[e.to] || e.weight.numerator().is_zero())?;
            }
            require(result.total == zero())
        }
        Proof::Factor { lower, diagonal } => {
            require(lower.len() == n && diagonal.len() == n)?;
            let mut det = one();
            for (i, (row, d)) in lower.iter().zip(diagonal).enumerate() {
                require(row.len() == n && d.numerator() > &Integer::zero())?;
                det = b.multiply_scalar(&det, d)?;
                for (j, x) in row.iter().enumerate() {
                    b.add_scalar(&zero(), x)?;
                    require(j < i || (i == j && *x == one()) || (i < j && *x == zero()))?;
                }
            }
            require(det == result.total)?;
            for (i, row) in a.iter().enumerate() {
                for (j, value) in row.iter().enumerate().take(i + 1) {
                    let mut sum = zero();
                    for (k, d) in diagonal.iter().enumerate().take(j + 1) {
                        let x = b.multiply_scalar(&lower[i][k], d)?;
                        let y = b.multiply_scalar(&x, &lower[j][k])?;
                        sum = b.add_scalar(&sum, &y)?;
                    }
                    require(&sum == value)?;
                }
            }
            Ok(())
        }
    }
}

#[test]
fn kirchhoff() {
    let ctx = EvaluationContext::default();
    let mut edges = Vec::new();
    for i in 0..4 {
        for j in 0..i {
            edges.push(edge(i, j, 1));
        }
    }
    let mut r = spanning_sum(&ctx, 4, &edges).unwrap();
    assert_eq!(r.total, edge(0, 0, 16).weight);
    if let Proof::Factor { lower, .. } = &mut r.proof {
        lower[1][0] = zero();
    }
    assert!(verify(&ctx, 4, &edges, &r).is_err());
    assert_eq!(spanning_sum(&ctx, 1, &[]).unwrap().total, one());
    assert_eq!(spanning_sum(&ctx, 5, &edges).unwrap().total, zero());
    let parallel = [edge(0, 1, 2), edge(1, 0, 1)];
    let sum = spanning_sum(&ctx, 2, &parallel).unwrap();
    assert_eq!(sum.total, edge(0, 0, 3).weight);
    assert!(spanning_sum(&ctx, 2, &[edge(0, 0, 1)]).is_err());
}

#[test]
fn fractional_products_and_zero_cut() {
    let ctx = EvaluationContext::default();
    let half = Rational::new(Integer::from(1), Integer::from(2)).unwrap();
    let mut e = [edge(0, 1, 0), edge(1, 2, 3), edge(0, 2, 0)];
    e[0].weight = half;
    let r = spanning_sum(&ctx, 3, &e).unwrap();
    let expected = Rational::new(Integer::from(3), Integer::from(2)).unwrap();
    assert_eq!(r.total, expected);
    e[0].weight = zero();
    let mut r = spanning_sum(&ctx, 3, &e).unwrap();
    assert_eq!(r.total, zero());
    r.proof = Proof::Disconnected(vec![false, true, false]);
    assert!(verify(&ctx, 3, &e, &r).is_err());
}
