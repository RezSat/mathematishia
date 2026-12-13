//! One-dimensional Dirichlet problems, with edge flux elimination.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub values: Vec<Rational>,
    pub stiffness: Vec<Rational>,
    /// One load per interior node.
    pub loads: Vec<Rational>,
    /// Sum of stiffness times squared differences, without a factor 1/2.
    pub energy: Rational,
}

// F_i = w_i (u_{i+1}-u_i). Equilibrium gives F_i = F_0 - prefix_i.
// Sum the differences to impose the right boundary and determine F_0.
// Positive weights give uniqueness by the zero-boundary energy identity.
fn solve(
    b: &mut WorkBudget,
    stiffness: Vec<Rational>,
    loads: Vec<Rational>,
    left: &Rational,
    right: &Rational,
) -> Result<Grid, Error> {
    let mut prefix = q(0);
    let mut resistance = q(0);
    let mut drop = b.subtract_scalar(right, left)?;
    for (i, w) in stiffness.iter().enumerate() {
        positive(w)?;
        if i > 0 {
            prefix = b.add_scalar(&prefix, &loads[i - 1])?;
        }
        let reciprocal = b.quotient(&q(1), w)?;
        resistance = b.add_scalar(&resistance, &reciprocal)?;
        let offset = b.quotient(&prefix, w)?;
        drop = b.add_scalar(&drop, &offset)?;
    }
    let mut flux = b.quotient(&drop, &resistance)?;
    let mut values = vec![left.clone()];
    let mut energy = q(0);
    let mut previous = q(0);
    for (i, w) in stiffness.iter().enumerate() {
        if i > 0 {
            flux = b.subtract_scalar(&flux, &loads[i - 1])?;
        }
        let step = b.quotient(&flux, w)?;
        let next = b.add_scalar(&values[i], &step)?;
        let delta = b.subtract_scalar(&next, &values[i])?;
        let checked = b.multiply_scalar(w, &delta)?;
        if i > 0 {
            require(b.subtract_scalar(&previous, &checked)? == loads[i - 1])?;
        }
        let contribution = b.multiply_scalar(&checked, &delta)?;
        energy = b.add_scalar(&energy, &contribution)?;
        previous = checked;
        values.push(next);
    }
    require(values.last() == Some(right))?;
    Ok(Grid {
        values,
        stiffness,
        loads,
        energy,
    })
}

/// Centered differences for -u''=forcing. Weights 1/h and loads h*f
/// give the standard second difference after multiplying by h.
pub fn differences(
    ctx: &EvaluationContext,
    domain: &[Rational; 2],
    endpoints: &[Rational; 2],
    forcing: &Poly,
    intervals: usize,
) -> Result<Grid, Error> {
    if intervals < 2 {
        return Err(Error::InvalidInput);
    }
    if intervals > 16 || forcing.coefficients().len() > 9 {
        return Err(Error::UnsupportedSize);
    }
    for x in domain.iter().chain(endpoints) {
        ctx.check_rational(x)?;
    }
    ctx.check_polynomial(forcing)?;
    let mut b = WorkBudget::new(ctx.limits());
    let span = b.subtract_scalar(&domain[1], &domain[0])?;
    positive(&span)?;
    let h = b.quotient(&span, &q(intervals))?;
    let w = b.quotient(&q(1), &h)?;
    let mut loads = Vec::new();
    for i in 1..intervals {
        let offset = b.multiply_scalar(&q(i), &h)?;
        let x = b.add_scalar(&domain[0], &offset)?;
        let value = b.evaluate(forcing, &x)?;
        loads.push(b.multiply_scalar(&h, &value)?);
    }
    let weights = vec![w; intervals];
    solve(&mut b, weights, loads, &endpoints[0], &endpoints[1])
}

fn integral(
    b: &mut WorkBudget,
    p: &Poly,
    left: &Rational,
    right: &Rational,
) -> Result<Rational, Error> {
    let antiderivative = primitive(b, p)?;
    let upper = b.evaluate(&antiderivative, right)?;
    let lower = b.evaluate(&antiderivative, left)?;
    Ok(b.subtract_scalar(&upper, &lower)?)
}

/// Continuous piecewise linear elements for -(k u')'=f, zero boundaries.
/// Each load polynomial uses the global coordinate on its element.
pub fn elements(
    ctx: &EvaluationContext,
    mesh: &[Rational],
    diffusion: &[Rational],
    forcing: &[Poly],
) -> Result<Grid, Error> {
    let n = diffusion.len();
    if n > 64 {
        return Err(Error::UnsupportedSize);
    }
    if n == 0 || mesh.len() != n + 1 || forcing.len() != n {
        return Err(Error::InvalidInput);
    }
    for x in mesh.iter().chain(diffusion) {
        ctx.check_rational(x)?;
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut weights = Vec::new();
    let mut loads = vec![q(0); n + 1];
    let coordinate = Poly::new(vec![q(0), q(1)]);
    for (i, p) in forcing.iter().enumerate() {
        if p.coefficients().len() > 9 {
            return Err(Error::UnsupportedSize);
        }
        ctx.check_polynomial(p)?;
        let (left, right) = (&mesh[i], &mesh[i + 1]);
        let h = b.subtract_scalar(right, left)?;
        positive(&h)?;
        positive(&diffusion[i])?;
        weights.push(b.quotient(&diffusion[i], &h)?);
        let weighted = b.multiply(p, &coordinate)?;
        let mass = integral(&mut b, p, left, right)?;
        let moment = integral(&mut b, &weighted, left, right)?;
        let shift = b.multiply_scalar(left, &mass)?;
        let centered = b.subtract_scalar(&moment, &shift)?;
        let upper = b.quotient(&centered, &h)?;
        let lower = b.subtract_scalar(&mass, &upper)?;
        loads[i] = b.add_scalar(&loads[i], &lower)?;
        loads[i + 1] = b.add_scalar(&loads[i + 1], &upper)?;
    }
    let grid = solve(&mut b, weights, loads[1..n].to_vec(), &q(0), &q(0))?;
    let mut work = q(0);
    for (load, value) in grid.loads.iter().zip(&grid.values[1..]) {
        let term = b.multiply_scalar(load, value)?;
        work = b.add_scalar(&work, &term)?;
    }
    require(work == grid.energy)?;
    Ok(grid)
}

#[test]
fn exact_loads_and_nonuniform_flux() {
    let ctx = EvaluationContext::default();
    let mesh = [q(0), f(1, 2), q(1)];
    let loads = [2, 2].map(|x| Poly::new(vec![q(x)]));
    let grid = elements(&ctx, &mesh, &[q(1), q(1)], &loads).unwrap();
    assert_eq!(grid.values[1], f(1, 4));
    assert_eq!(grid.energy, f(1, 4));
    let edge = [q(0), q(0)];
    let fd = differences(&ctx, &[q(0), q(1)], &edge, &loads[0], 2).unwrap();
    assert_eq!(fd, grid);
    let mesh = [q(0), f(1, 3), q(1)];
    let grid = elements(&ctx, &mesh, &[q(1), q(2)], &loads).unwrap();
    assert_eq!(grid.values[1], f(1, 6));
    assert!(elements(&ctx, &mesh, &[q(0), q(2)], &loads).is_err());
}
