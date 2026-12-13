//! Exact polynomial weighted least squares, not distributional inference.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fit {
    pub coefficients: System,
    pub positive_rows: Vec<usize>,
    pub fitted: Vec<Rational>,
    pub residual: Vec<Rational>,
    pub weighted_sse: Rational,
    pub r_squared: Option<Rational>,
}

struct Design {
    rows: Rows,
    response: Vec<Rational>,
    weights: Vec<Rational>,
    indices: Vec<usize>,
}

fn design(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    x: &[Rational],
    y: &[Rational],
    w: &[Rational],
    degree: usize,
) -> Result<Design, Error> {
    if x.len() > 256 || degree > 4 || degree > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    if x.is_empty() || x.len() != y.len() || x.len() != w.len() {
        return Err(Error::InvalidInput);
    }
    for row in [x, y, w] {
        admit(ctx, b, row)?;
    }
    let mut result = Design {
        rows: Vec::new(),
        response: Vec::new(),
        weights: Vec::new(),
        indices: Vec::new(),
    };
    for (i, weight) in w.iter().enumerate() {
        if weight.numerator() < &Integer::zero() {
            return Err(Error::InvalidInput);
        }
        if *weight == q(0) {
            continue;
        }
        let mut row = vec![q(1)];
        for j in 0..degree {
            row.push(b.multiply_scalar(&row[j], &x[i])?);
        }
        result.rows.push(row);
        result.response.push(y[i].clone());
        result.weights.push(weight.clone());
        result.indices.push(i);
    }
    if result.indices.is_empty() {
        return Err(Error::InvalidInput);
    }
    Ok(result)
}

fn gram(b: &mut WorkBudget, d: &Design) -> Result<(Rows, Vec<Rational>), Error> {
    let p = d.rows[0].len();
    let mut g = vec![vec![q(0); p]; p];
    let mut rhs = vec![q(0); p];
    for (row, (w, y)) in d.rows.iter().zip(d.weights.iter().zip(&d.response)) {
        for (j, gj) in g.iter_mut().enumerate() {
            let wx = b.multiply_scalar(w, &row[j])?;
            for (k, v) in gj.iter_mut().enumerate() {
                let term = b.multiply_scalar(&wx, &row[k])?;
                *v = b.add_scalar(v, &term)?;
            }
            let term = b.multiply_scalar(&wx, y)?;
            rhs[j] = b.add_scalar(&rhs[j], &term)?;
        }
    }
    Ok((g, rhs))
}

fn metrics(b: &mut WorkBudget, d: &Design, coefficients: System) -> Result<Fit, Error> {
    let beta = representative(&coefficients)?;
    let fitted = apply(b, &d.rows, beta)?;
    let mut residual = Vec::new();
    let mut weighted_sse = q(0);
    let mut sum_w = q(0);
    let mut sum_wy = q(0);
    for ((y, pred), w) in d.response.iter().zip(&fitted).zip(&d.weights) {
        let r = b.subtract_scalar(y, pred)?;
        let wr = b.multiply_scalar(w, &r)?;
        let term = b.multiply_scalar(&wr, &r)?;
        weighted_sse = b.add_scalar(&weighted_sse, &term)?;
        sum_w = b.add_scalar(&sum_w, w)?;
        let wy = b.multiply_scalar(w, y)?;
        sum_wy = b.add_scalar(&sum_wy, &wy)?;
        residual.push(r);
    }
    let mean = b.quotient(&sum_wy, &sum_w)?;
    let mut sst = q(0);
    let mut explained = q(0);
    let mut weighted_residual = Vec::new();
    for ((y, pred), (w, r)) in d
        .response
        .iter()
        .zip(&fitted)
        .zip(d.weights.iter().zip(&residual))
    {
        let dy = b.subtract_scalar(y, &mean)?;
        let dp = b.subtract_scalar(pred, &mean)?;
        let yy = b.multiply_scalar(&dy, &dy)?;
        let pp = b.multiply_scalar(&dp, &dp)?;
        let wy = b.multiply_scalar(w, &yy)?;
        let wp = b.multiply_scalar(w, &pp)?;
        sst = b.add_scalar(&sst, &wy)?;
        explained = b.add_scalar(&explained, &wp)?;
        weighted_residual.push(b.multiply_scalar(w, r)?);
    }
    for j in 0..d.rows[0].len() {
        require(dot(b, &weighted_residual, d.rows.iter().map(|row| &row[j]))? == q(0))?;
    }
    for v in &coefficients.rank.kernel {
        require(apply(b, &d.rows, v)?.iter().all(|x| *x == q(0)))?;
    }
    require(dot(b, &weighted_residual, d.response.iter())? == weighted_sse)?;
    require(b.add_scalar(&weighted_sse, &explained)? == sst)?;
    let r_squared = if sst == q(0) {
        None
    } else {
        Some(b.quotient(&explained, &sst)?)
    };
    Ok(Fit {
        coefficients,
        positive_rows: d.indices.clone(),
        fitted,
        residual,
        weighted_sse,
        r_squared,
    })
}

/// Zero-weight rows do not identify predictions. A rank-deficient fit
/// returns all minimizing coefficients, not a uniquely identified polynomial.
pub fn polynomial_fit(
    ctx: &EvaluationContext,
    x: &[Rational],
    y: &[Rational],
    w: &[Rational],
    degree: usize,
) -> Result<Fit, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let d = design(ctx, &mut b, x, y, w, degree)?;
    let (g, rhs) = gram(&mut b, &d)?;
    let coefficients = solve_rows(&mut b, &g, &rhs)?;
    metrics(&mut b, &d, coefficients)
}

pub fn verify_fit(
    ctx: &EvaluationContext,
    x: &[Rational],
    y: &[Rational],
    w: &[Rational],
    degree: usize,
    proof: &Fit,
) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let d = design(ctx, &mut b, x, y, w, degree)?;
    let (g, rhs) = gram(&mut b, &d)?;
    require(proof.positive_rows == d.indices)?;
    require(proof.fitted.len() == d.indices.len() && proof.residual.len() == d.indices.len())?;
    admit(ctx, &mut b, &proof.fitted)?;
    admit(ctx, &mut b, &proof.residual)?;
    admit(ctx, &mut b, std::slice::from_ref(&proof.weighted_sse))?;
    if let Some(r) = &proof.r_squared {
        admit(ctx, &mut b, std::slice::from_ref(r))?;
    }
    validate(&mut b, &g, &rhs, &proof.coefficients)?;
    require(metrics(&mut b, &d, proof.coefficients.clone())? == *proof)
}

#[test]
fn exact_line_and_zero_weight() {
    let c = EvaluationContext::default();
    let x = [q(0), q(1), q(2), q(3)];
    let y = [q(1), q(3), q(5), q(999)];
    let w = [q(1), q(2), q(1), q(0)];
    let mut f = polynomial_fit(&c, &x, &y, &w, 1).unwrap();
    assert_eq!(
        f.coefficients.solution,
        LinearSystemSolution::Unique(vec![q(1), q(2)])
    );
    assert_eq!(f.positive_rows, [0, 1, 2]);
    assert_eq!(f.weighted_sse, q(0));
    assert_eq!(f.r_squared, Some(q(1)));
    verify_fit(&c, &x, &y, &w, 1, &f).unwrap();
    f.fitted[0] = q(9);
    assert!(verify_fit(&c, &x, &y, &w, 1, &f).is_err());
    let v = [q(1), q(1), q(1)];
    assert!(matches!(
        polynomial_fit(&c, &v, &v, &v, 2)
            .unwrap()
            .coefficients
            .solution,
        LinearSystemSolution::Infinite { .. }
    ));
    assert!(polynomial_fit(&c, &v, &v, &[q(0), q(0), q(0)], 1).is_err());
}
