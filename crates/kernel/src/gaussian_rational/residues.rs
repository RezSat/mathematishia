//! Rational functions over Q(i), coefficients in ascending order.
//! No branch cuts, principal values or approximate pole locations.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laurent {
    pub denominator_order: usize,
    /// Zero indicates a removable singularity.
    pub pole_order: usize,
    /// Coefficients of w^-m through w^-1, w = z - center.
    pub principal: Vec<Complex>,
}

impl Laurent {
    pub fn residue(&self) -> Option<&Complex> {
        self.principal.last()
    }
}

fn trim(p: &mut Vec<Complex>) {
    while p.len() > 1 && p.last() == Some(&z(0, 0)) {
        p.pop();
    }
}

fn prepare(
    ctx: &EvaluationContext,
    n: &[Complex],
    d: &[Complex],
) -> Result<(WorkBudget, Vec<Complex>), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    polynomial(ctx, &mut b, n)?;
    polynomial(ctx, &mut b, d)?;
    let mut denominator = d.to_vec();
    trim(&mut denominator);
    if denominator.len() == 1 && denominator[0] == z(0, 0) {
        return Err(Error::Undefined);
    }
    Ok((b, denominator))
}

// Horner substitution z=a+w, retaining all coefficients.
fn translate(b: &mut WorkBudget, p: &[Complex], a: &Complex) -> Result<Vec<Complex>, Error> {
    let mut out = vec![p[p.len() - 1].clone()];
    for c in p.iter().rev().skip(1) {
        out.push(z(0, 0));
        for i in (1..out.len()).rev() {
            out[i] = out[i].product(b, a)?.sum(b, &out[i - 1])?;
        }
        out[0] = out[0].product(b, a)?.sum(b, c)?;
    }
    Ok(out)
}

fn expansion(
    b: &mut WorkBudget,
    numerator: &[Complex],
    denominator: &[Complex],
    center: &Complex,
) -> Result<Laurent, Error> {
    let d = translate(b, denominator, center)?;
    let m = d.iter().take_while(|x| **x == z(0, 0)).count();
    if m == 0 {
        return Err(Error::InvalidInput);
    }
    if m > 8 {
        return Err(Error::UnsupportedSize);
    }
    let h = &d[m..];
    let inverse = h[0].reciprocal(b)?;
    let mut n = translate(b, numerator, center)?;
    n.resize(m, z(0, 0));
    let valuation = n.iter().take_while(|x| **x == z(0, 0)).count();
    let mut principal: Vec<Complex> = Vec::with_capacity(m);
    for (i, target) in n.iter().enumerate() {
        let mut remainder = target.clone();
        for (j, x) in h.iter().enumerate().take(i + 1).skip(1) {
            let term = x.product(b, &principal[i - j])?;
            remainder.re = b.subtract_scalar(&remainder.re, &term.re)?;
            remainder.im = b.subtract_scalar(&remainder.im, &term.im)?;
        }
        principal.push(remainder.product(b, &inverse)?);
    }
    // Independent truncated convolution H * principal = N mod w^m.
    let mut product = vec![z(0, 0); m];
    for (i, x) in principal.iter().enumerate() {
        for (j, y) in h.iter().take(m - i).enumerate() {
            let term = x.product(b, y)?;
            product[i + j] = product[i + j].sum(b, &term)?;
        }
    }
    require(product == n)?;
    Ok(Laurent {
        denominator_order: m,
        pole_order: m - valuation,
        principal,
    })
}

pub fn at(
    ctx: &EvaluationContext,
    numerator: &[Complex],
    denominator: &[Complex],
    center: &Complex,
) -> Result<Laurent, Error> {
    let (mut b, d) = prepare(ctx, numerator, denominator)?;
    center.admit(ctx, &mut b)?;
    expansion(&mut b, numerator, &d, center)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Integral {
    /// Integral equals pi times this exact Gaussian rational.
    pub pi_coefficient: Complex,
    pub expansions: Vec<Laurent>,
}

fn position(
    b: &mut WorkBudget,
    x: &Rational,
    lo: &Rational,
    hi: &Rational,
) -> Result<std::cmp::Ordering, Error> {
    let left = b.subtract_scalar(x, lo)?;
    let right = b.subtract_scalar(hi, x)?;
    Ok(left
        .numerator()
        .min(right.numerator())
        .cmp(&Integer::zero()))
}

/// Counterclockwise axis-aligned rectangle. Provide every distinct
/// denominator root once. Removable points use analytic continuation.
pub fn rectangle(
    ctx: &EvaluationContext,
    numerator: &[Complex],
    denominator: &[Complex],
    roots: &[Complex],
    low: &Complex,
    high: &Complex,
) -> Result<Integral, Error> {
    let (mut b, d) = prepare(ctx, numerator, denominator)?;
    low.admit(ctx, &mut b)?;
    high.admit(ctx, &mut b)?;
    let width = b.subtract_scalar(&high.re, &low.re)?;
    let height = b.subtract_scalar(&high.im, &low.im)?;
    if width.numerator() <= &Integer::zero() || height.numerator() <= &Integer::zero() {
        return Err(Error::InvalidInput);
    }
    require(roots.len() < d.len())?;
    let mut expansions = Vec::new();
    let mut sum = z(0, 0);
    let mut degree = 0;
    for (i, a) in roots.iter().enumerate() {
        a.admit(ctx, &mut b)?;
        b.charge(i as u64)?;
        require(!roots[..i].contains(a))?;
        let series = expansion(&mut b, numerator, &d, a)?;
        degree += series.denominator_order;
        let x = position(&mut b, &a.re, &low.re, &high.re)?;
        let y = position(&mut b, &a.im, &low.im, &high.im)?;
        if series.pole_order > 0 && !x.is_lt() && !y.is_lt() {
            if x.is_eq() || y.is_eq() {
                return Err(Error::BoundaryPole);
            }
            let residue = series.residue().ok_or(Error::InvalidCertificate)?;
            sum = sum.sum(&mut b, residue)?;
        }
        expansions.push(series);
    }
    // Distinct verified linear factors with their exact multiplicities
    // exhaust the degree, hence no unlisted pole can remain.
    require(degree + 1 == d.len())?;
    Ok(Integral {
        pi_coefficient: z(0, 2).product(&mut b, &sum)?,
        expansions,
    })
}

#[test]
fn repeated_and_boundary() {
    let ctx = EvaluationContext::default();
    let one = z(1, 0);
    let d = [z(1, 0), z(-2, 0), z(1, 0)];
    let n = [z(0, 0), z(1, 0)];
    let r = at(&ctx, &n, &d, &one).unwrap();
    assert_eq!(r.residue(), Some(&one));
    assert_eq!(at(&ctx, &d, &d, &one).unwrap().pole_order, 0);
    let denom = [z(1, 0), z(0, 0), z(1, 0)];
    let roots = [z(0, -1), z(0, 1)];
    let integral = |r: &[Complex], h| rectangle(&ctx, &[z(1, 0)], &denom, r, &z(-1, 0), &z(1, h));
    assert_eq!(integral(&roots, 2).unwrap().pi_coefficient, one);
    assert_eq!(integral(&roots, 1), Err(Error::BoundaryPole));
    assert_eq!(integral(&roots[1..], 2), Err(Error::InvalidCertificate));
}
