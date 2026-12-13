//! Rational time steps with explicit stability conditions.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decay {
    pub amplification: Rational,
    pub values: Vec<Rational>,
    pub absolute_error_bounds: Vec<Rational>,
}

/// Backward Euler for y'=-lambda y. For z=h lambda >= 0,
/// 1-z <= exp(-z) <= R=1/(1+z). Therefore 0 <= R-exp(-z) <= z^2 R.
/// Since both factors lie in [0,1], the absolute error is also at most
/// |y0| R^k. Use the smaller of this and the propagated defect bound.
pub fn decay(
    ctx: &EvaluationContext,
    initial: &Rational,
    lambda: &Rational,
    h: &Rational,
    steps: usize,
) -> Result<Decay, Error> {
    if steps > 4096 {
        return Err(Error::UnsupportedSize);
    }
    for x in [initial, lambda, h] {
        ctx.check_rational(x)?;
    }
    positive(h)?;
    if lambda.numerator() < &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let z = b.multiply_scalar(lambda, h)?;
    let divisor = b.add_scalar(&q(1), &z)?;
    let amplification = b.quotient(&q(1), &divisor)?;
    let linear = b.subtract_scalar(&q(1), &z)?;
    let gap = b.subtract_scalar(&amplification, &linear)?;
    let defect = b.multiply_scalar(&gap, &magnitude(initial))?;
    let mut values = vec![initial.clone()];
    let mut absolute_error_bounds = vec![q(0)];
    for i in 0..steps {
        let next = b.multiply_scalar(&amplification, &values[i])?;
        require(b.multiply_scalar(&divisor, &next)? == values[i])?;
        let carried = b.multiply_scalar(&amplification, &absolute_error_bounds[i])?;
        let bound = b.add_scalar(&carried, &defect)?;
        let direct = magnitude(&next);
        let difference = b.subtract_scalar(&bound, &direct)?;
        let smaller = if difference.numerator() > &Integer::zero() {
            direct
        } else {
            bound
        };
        absolute_error_bounds.push(smaller);
        values.push(next);
    }
    Ok(Decay {
        amplification,
        values,
        absolute_error_bounds,
    })
}

fn magnitude(x: &Rational) -> Rational {
    if x.numerator() < &Integer::zero() {
        -x
    } else {
        x.clone()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heat {
    pub ratio: Rational,
    pub final_grid: Vec<Rational>,
    pub maximum_norms: Vec<Rational>,
}

fn norm(b: &mut WorkBudget, grid: &[Rational]) -> Result<Rational, Error> {
    let mut maximum = q(0);
    for value in grid {
        let size = magnitude(value);
        if b.subtract_scalar(&size, &maximum)?.numerator() > &Integer::zero() {
            maximum = size;
        }
    }
    Ok(maximum)
}

/// Explicit one-dimensional heat update with zero Dirichlet endpoints.
/// Grid includes both endpoints. Discrete maximum principle only.
pub fn heat(
    ctx: &EvaluationContext,
    grid: &[Rational],
    length: &Rational,
    diffusivity: &Rational,
    dt: &Rational,
    steps: usize,
) -> Result<Heat, Error> {
    if steps > 4096 || grid.len() > 65 {
        return Err(Error::UnsupportedSize);
    }
    for x in [length, diffusivity, dt] {
        ctx.check_rational(x)?;
        positive(x)?;
    }
    for x in grid {
        ctx.check_rational(x)?;
    }
    if grid.len() < 3 || grid[0] != q(0) || grid[grid.len() - 1] != q(0) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let spacing = b.quotient(length, &q(grid.len() - 1))?;
    let square = b.multiply_scalar(&spacing, &spacing)?;
    let scale = b.multiply_scalar(diffusivity, dt)?;
    let ratio = b.quotient(&scale, &square)?;
    let sides = b.add_scalar(&ratio, &ratio)?;
    let center = b.subtract_scalar(&q(1), &sides)?;
    if center.numerator() < &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    let mut current = grid.to_vec();
    let mut next = vec![q(0); grid.len()];
    let mut maximum_norms = vec![norm(&mut b, grid)?];
    for k in 0..steps {
        b.charge(grid.len() as u64)?;
        for (i, triple) in current.windows(3).enumerate() {
            let sum = b.add_scalar(&triple[0], &triple[2])?;
            let neighbors = b.multiply_scalar(&ratio, &sum)?;
            let middle = b.multiply_scalar(&center, &triple[1])?;
            next[i + 1] = b.add_scalar(&middle, &neighbors)?;
        }
        let maximum = norm(&mut b, &next)?;
        let increase = b.subtract_scalar(&maximum, &maximum_norms[k])?;
        require(increase.numerator() <= &Integer::zero())?;
        maximum_norms.push(maximum);
        std::mem::swap(&mut current, &mut next);
    }
    Ok(Heat {
        ratio,
        final_grid: current,
        maximum_norms,
    })
}

#[test]
fn stiff_decay_and_cfl_boundary() {
    let ctx = EvaluationContext::default();
    let stiff = decay(&ctx, &q(1), &q(100), &f(1, 10), 2).unwrap();
    assert_eq!(stiff.values[2], f(1, 121));
    let flat = decay(&ctx, &q(1), &q(0), &q(1), 2).unwrap();
    assert_eq!(flat.absolute_error_bounds, vec![q(0); 3]);
    let initial = [q(0), q(1), q(0)];
    let run = |dt| heat(&ctx, &initial, &q(1), &q(1), &dt, 1);
    assert_eq!(run(f(1, 8)).unwrap().final_grid, vec![q(0); 3]);
    assert_eq!(run(f(1, 7)), Err(Error::InvalidInput));
}
