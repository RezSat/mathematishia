//! Exact polynomial and formal solutions. A finite jet certifies only its
//! displayed residual order. No convergence theorem is inferred.
use super::*;
use crate::LinearSystemSolution;
use crate::linear_certificates::{self, solve_rows};
use crate::transforms::Signal;

pub mod local;

fn constant(x: Rational) -> Poly {
    Poly::new(vec![x])
}

fn coefficient(p: &Poly, k: usize) -> Rational {
    p.coefficients().get(k).cloned().unwrap_or_else(|| q(0))
}

fn derivative(b: &mut WorkBudget, p: &Poly, rate: &Rational) -> Result<Poly, Error> {
    let dp = b.differentiate(p)?;
    let scaled = b.multiply(p, &constant(rate.clone()))?;
    Ok(b.add(&dp, &scaled)?)
}

// Apply L(D) to exp(rate*x) p(x) with the exponential factored out.
fn apply(b: &mut WorkBudget, op: &Poly, p: &Poly, rate: &Rational) -> Result<Poly, Error> {
    let mut value = Poly::zero();
    for x in op.coefficients().iter().rev() {
        let shifted = derivative(b, &value, rate)?;
        let term = b.multiply(p, &constant(x.clone()))?;
        value = b.add(&shifted, &term)?;
    }
    Ok(value)
}

fn solve(
    b: &mut WorkBudget,
    rows: &[Vec<Rational>],
    rhs: &[Rational],
) -> Result<Vec<Rational>, Error> {
    let result = solve_rows(b, rows, rhs).map_err(|e| match e {
        linear_certificates::Error::Evaluation(error) => Error::Evaluation(error),
        _ => Error::InvalidCertificate,
    })?;
    match result.solution {
        LinearSystemSolution::Unique(x) => Ok(x),
        _ => Err(Error::InvalidCertificate),
    }
}

fn operator(ctx: &EvaluationContext, b: &mut WorkBudget, op: &Poly) -> Result<usize, Error> {
    polynomial(ctx, b, op, 4)?;
    op.degree().filter(|&n| n > 0).ok_or(Error::InvalidInput)
}

/// Solve L(D)y=0 from the derivative jet at zero. The caller supplies
/// rational characteristic roots repeated according to multiplicity.
/// Matching the full factorization and invertible initial-jet matrix
/// prevents a missing mode from being accepted as a complete basis.
pub fn homogeneous(
    ctx: &EvaluationContext,
    op: &Poly,
    roots: &[Rational],
    initial: &[Rational],
) -> Result<Vec<Signal>, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    let n = operator(ctx, &mut b, op)?;
    if roots.len() != n || initial.len() != n {
        return Err(Error::InvalidInput);
    }
    for x in roots.iter().chain(initial) {
        admit(ctx, &mut b, x)?;
    }
    let mut product = constant(coefficient(op, n));
    let mut rows = vec![vec![q(0); n]; n];
    let mut basis = Vec::new();
    for (j, rate) in roots.iter().enumerate() {
        let factor = Poly::new(vec![-rate, q(1)]);
        product = b.multiply(&product, &factor)?;
        let order = roots[..j].iter().filter(|x| *x == rate).count();
        let mut coefficients = vec![q(0); order + 1];
        coefficients[order] = q(1);
        let p = Poly::new(coefficients);
        let mut jet = p.clone();
        for row in &mut rows {
            row[j] = coefficient(&jet, 0);
            jet = derivative(&mut b, &jet, rate)?;
        }
        basis.push(Signal {
            polynomial: p,
            rate: rate.clone(),
        });
    }
    if product != *op {
        return Err(Error::InvalidInput);
    }
    let weights = solve(&mut b, &rows, initial)?;
    for (mode, weight) in basis.iter_mut().zip(weights) {
        require(apply(&mut b, op, &mode.polynomial, &mode.rate)?.is_zero())?;
        mode.polynomial = b.multiply(&mode.polynomial, &constant(weight))?;
    }
    Ok(basis)
}

fn particular(
    b: &mut WorkBudget,
    op: &Poly,
    forcing: &Poly,
    rate: &Rational,
) -> Result<Poly, Error> {
    let shifted = translate(b, op, rate)?;
    let order = shifted
        .coefficients()
        .iter()
        .position(|x| *x != q(0))
        .ok_or(Error::InvalidInput)?;
    let n = forcing.coefficients().len();
    if n == 0 {
        return Ok(Poly::zero());
    }
    let mut rows = vec![vec![q(0); n]; n];
    for j in 0..n {
        let mut monomial = vec![q(0); order + j + 1];
        monomial[order + j] = q(1);
        let image = apply(b, &shifted, &Poly::new(monomial), &q(0))?;
        require(image.degree() == Some(j))?;
        for (row, x) in rows.iter_mut().zip(image.coefficients()) {
            row[j] = x.clone();
        }
    }
    let mut coefficients = vec![q(0); order];
    coefficients.extend(solve(b, &rows, forcing.coefficients())?);
    let solution = Poly::new(coefficients);
    require(apply(b, op, &solution, rate)? == *forcing)?;
    Ok(solution)
}

/// One particular solution of L(D)y=P exp(a x), retaining resonance.
pub fn forced(ctx: &EvaluationContext, op: &Poly, forcing: &Signal) -> Result<Signal, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    operator(ctx, &mut b, op)?;
    polynomial(ctx, &mut b, &forcing.polynomial, 8)?;
    admit(ctx, &mut b, &forcing.rate)?;
    let solution = particular(&mut b, op, &forcing.polynomial, &forcing.rate)?;
    Ok(Signal {
        polynomial: solution,
        rate: forcing.rate.clone(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstOrder {
    pub polynomial: Poly,
    /// Add amplitude times exp(rate * (x - origin)). None is a free constant.
    pub amplitude: Option<Rational>,
    pub rate: Rational,
    pub origin: Rational,
}

/// y' + a y = p, with an optional pair (x0,y0).
pub fn first_order(
    ctx: &EvaluationContext,
    a: &Rational,
    p: &Poly,
    initial: Option<(&Rational, &Rational)>,
) -> Result<FirstOrder, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit(ctx, &mut b, a)?;
    polynomial(ctx, &mut b, p, 16)?;
    let op = Poly::new(vec![a.clone(), q(1)]);
    let polynomial = particular(&mut b, &op, p, &q(0))?;
    let (origin, amplitude) = if let Some((x, y)) = initial {
        admit(ctx, &mut b, x)?;
        admit(ctx, &mut b, y)?;
        let value = b.evaluate(&polynomial, x)?;
        let c = b.subtract_scalar(y, &value)?;
        require(b.add_scalar(&value, &c)? == *y)?;
        (x.clone(), Some(c))
    } else {
        (q(0), None)
    };
    Ok(FirstOrder {
        polynomial,
        amplitude,
        rate: -a,
        origin,
    })
}

#[test]
fn repeated_modes_and_resonant_forcing() {
    let ctx = EvaluationContext::default();
    let op = Poly::new(vec![q(1), -q(2), q(1)]);
    let roots = [q(1), q(1)];
    let modes = homogeneous(&ctx, &op, &roots, &[q(2), q(5)]).unwrap();
    assert_eq!(modes[1].polynomial.coefficients(), &[q(0), q(3)]);
    assert!(homogeneous(&ctx, &op, &[q(1), q(2)], &roots).is_err());
    let source = Signal {
        polynomial: constant(q(1)),
        rate: q(1),
    };
    let result = forced(&ctx, &op, &source).unwrap();
    let half = Rational::new(1.into(), 2.into()).unwrap();
    assert_eq!(result.polynomial.coefficients(), &[q(0), q(0), half]);
    let ivp = first_order(&ctx, &q(0), &constant(q(2)), Some((&q(1), &q(5)))).unwrap();
    assert_eq!(ivp.amplitude, Some(q(3)));
}
