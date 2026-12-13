//! Gaussian models with exact rational moments. No distribution tail,
//! significance decision or confidence interval is inferred.
use super::*;

pub mod weighted;

fn positive(b: &mut WorkBudget, matrix: &[Vec<Rational>]) -> Result<Ldl, Error> {
    match ldl(b, matrix)? {
        Definiteness::Positive(factor) => Ok(factor),
        Definiteness::NonPositive { .. } => Err(Error::NotPositiveDefinite),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conditional {
    pub mean: Vec<Rational>,
    pub covariance: Vec<Vec<Rational>>,
    pub gain: Vec<Vec<Rational>>,
    pub factor: Ldl,
}

/// Condition a nonsingular multivariate normal on the last k coordinates.
/// Gain rows solve S22 g_i = S21[:,i], checked against the original block.
pub fn conditional_normal(
    ctx: &EvaluationContext,
    mean: &[Rational],
    covariance: &[Vec<Rational>],
    observed: &[Rational],
) -> Result<Conditional, Error> {
    let n = mean.len();
    let k = observed.len();
    if n > 8 {
        return Err(Error::UnsupportedSize);
    }
    if k == 0 || k >= n || covariance.len() != n || covariance.iter().any(|row| row.len() != n) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, mean)?;
    admit(ctx, &mut b, observed)?;
    for (i, row) in covariance.iter().enumerate() {
        admit(ctx, &mut b, row)?;
        if (0..i).any(|j| row[j] != covariance[j][i]) {
            return Err(Error::InvalidInput);
        }
    }
    positive(&mut b, covariance)?;
    let p = n - k;
    let block: Rows = covariance[p..].iter().map(|r| r[p..].to_vec()).collect();
    let factor = positive(&mut b, &block)?;
    let mut delta = Vec::new();
    for (x, mu) in observed.iter().zip(&mean[p..]) {
        delta.push(b.subtract_scalar(x, mu)?);
    }
    let mut updated = Vec::new();
    let mut gain = Vec::new();
    let mut schur = Vec::new();
    for (i, row) in covariance[..p].iter().enumerate() {
        let g = solve_factored(&mut b, &block, &factor, &row[p..])?;
        let shift = dot(&mut b, &g, delta.iter())?;
        updated.push(b.add_scalar(&mean[i], &shift)?);
        let mut reduced = Vec::new();
        for (j, other) in covariance[..p].iter().enumerate() {
            let correction = dot(&mut b, &g, other[p..].iter())?;
            reduced.push(b.subtract_scalar(&row[j], &correction)?);
        }
        gain.push(g);
        schur.push(reduced);
    }
    let factor = positive(&mut b, &schur)?;
    Ok(Conditional {
        mean: updated,
        covariance: schur,
        gain,
        factor,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contrast {
    pub projection: Projection,
    pub degrees: usize,
    pub residual_variance: Rational,
    pub covariance: Vec<Vec<Rational>>,
    pub estimate: Rational,
    pub variance: Rational,
    /// Variance of a new independent observation at this design row.
    pub prediction_variance: Rational,
    /// Signed t is the numerator divided by sqrt(variance).
    /// Zero variance leaves the statistic undefined.
    pub t_numerator: Option<Rational>,
}

/// Fixed full-rank design, independent centered normal errors of common
/// variance. A contrast row can also be used as a new prediction row.
pub fn normal_contrast(
    ctx: &EvaluationContext,
    design: &[Vec<Rational>],
    response: &[Rational],
    contrast: &[Rational],
    null: &Rational,
) -> Result<Contrast, Error> {
    let n = design.len();
    let p = contrast.len();
    if n > 256 || p > 8 {
        return Err(Error::UnsupportedSize);
    }
    if p == 0 || n <= p || response.len() != n || design.iter().any(|r| r.len() != p) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, response)?;
    admit(ctx, &mut b, contrast)?;
    ctx.check_rational(null)?;
    for row in design {
        admit(ctx, &mut b, row)?;
    }
    let projection = project_rows(&mut b, design, response)?;
    let LinearSystemSolution::Unique(beta) = &projection.coefficients.solution else {
        return Err(Error::Singular);
    };
    let estimate = dot(&mut b, beta, contrast.iter())?;
    let degrees = n - p;
    let residual_variance = b.quotient(&projection.sse, &q(degrees))?;
    let (gram, _) = normal_equations(&mut b, design, response)?;
    let factor = positive(&mut b, &gram)?;
    let mut covariance = Vec::new();
    for j in 0..p {
        let mut rhs = vec![q(0); p];
        rhs[j] = residual_variance.clone();
        covariance.push(solve_factored(&mut b, &gram, &factor, &rhs)?);
    }
    let direction = apply(&mut b, &covariance, contrast)?;
    let variance = dot(&mut b, contrast, direction.iter())?;
    require(variance.numerator() >= &Integer::zero())?;
    let prediction_variance = b.add_scalar(&variance, &residual_variance)?;
    let t_numerator = if variance == q(0) {
        None
    } else {
        Some(b.subtract_scalar(&estimate, null)?)
    };
    Ok(Contrast {
        projection,
        degrees,
        residual_variance,
        covariance,
        estimate,
        variance,
        prediction_variance,
        t_numerator,
    })
}

#[test]
fn gaussian_block_and_slope() {
    let ctx = EvaluationContext::default();
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let sigma = [vec![q(1), f(1, 2)], vec![f(1, 2), q(1)]];
    let mu = [q(0), q(0)];
    let model = conditional_normal(&ctx, &mu, &sigma, &[q(2)]).unwrap();
    assert_eq!(model.mean, [q(1)]);
    assert_eq!(model.covariance[0][0], f(3, 4));
    let singular = [vec![q(1), q(1)], vec![q(1), q(1)]];
    assert_eq!(
        conditional_normal(&ctx, &mu, &singular, &[q(2)]),
        Err(Error::NotPositiveDefinite)
    );
    let x = [0, 1, 2].map(|v| vec![q(1), q(v)]);
    let slope = [q(0), q(1)];
    let fit = |y: &[Rational]| normal_contrast(&ctx, &x, y, &slope, &q(0)).unwrap();
    let result = fit(&[q(1), q(2), q(2)]);
    assert_eq!(result.estimate, f(1, 2));
    assert_eq!(result.variance, f(1, 12));
    assert_eq!(result.prediction_variance, f(1, 4));
    assert_eq!(fit(&[q(1), q(2), q(3)]).t_numerator, None);
}
