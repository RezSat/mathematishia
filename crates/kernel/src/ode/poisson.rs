//! Five-point negative Laplacian on a rectangle with homogeneous Dirichlet
//! data. Only interior values are stored, in row-major order.
use super::*;

fn dot(b: &mut WorkBudget, x: &[Rational], y: &[Rational]) -> Result<Rational, Error> {
    let mut result = q(0);
    for (u, v) in x.iter().zip(y) {
        let term = b.multiply_scalar(u, v)?;
        result = b.add_scalar(&result, &term)?;
    }
    Ok(result)
}

struct Stencil {
    nx: usize,
    ny: usize,
    wx: Rational,
    wy: Rational,
}

impl Stencil {
    fn apply(&self, b: &mut WorkBudget, x: &[Rational]) -> Result<Vec<Rational>, Error> {
        let mut out = Vec::new();
        for (i, value) in x.iter().enumerate() {
            let col = i % self.nx;
            let row = i / self.nx;
            let mut sum = q(0);
            for (coordinate, size, stride, weight) in [
                (col, self.nx, 1, &self.wx),
                (row, self.ny, self.nx, &self.wy),
            ] {
                let mut delta = b.add_scalar(value, value)?;
                if coordinate > 0 {
                    delta = b.subtract_scalar(&delta, &x[i - stride])?;
                }
                if coordinate + 1 < size {
                    delta = b.subtract_scalar(&delta, &x[i + stride])?;
                }
                let term = b.multiply_scalar(&delta, weight)?;
                sum = b.add_scalar(&sum, &term)?;
            }
            out.push(sum);
        }
        Ok(out)
    }
}

fn weight(b: &mut WorkBudget, length: &Rational, n: usize) -> Result<Rational, Error> {
    positive(length)?;
    let reciprocal = b.quotient(&q(n + 1), length)?;
    Ok(b.multiply_scalar(&reciprocal, &reciprocal)?)
}

/// Exact conjugate gradients. Positive edge weights and a zero boundary
/// make the discrete energy positive definite. Return only after checking
/// the full stencil residual. No continuum smoothness is assumed.
pub fn solve(
    ctx: &EvaluationContext,
    width: &Rational,
    height: &Rational,
    forcing: &[Vec<Rational>],
) -> Result<Vec<Vec<Rational>>, Error> {
    let nx = forcing.first().map_or(0, Vec::len);
    let ny = forcing.len();
    if nx > 8 || ny > 8 {
        return Err(Error::UnsupportedSize);
    }
    if nx == 0 || forcing.iter().any(|row| row.len() != nx) {
        return Err(Error::InvalidInput);
    }
    ctx.check_rational(width)?;
    ctx.check_rational(height)?;
    for x in forcing.iter().flatten() {
        ctx.check_rational(x)?;
    }
    let mut b = WorkBudget::new(ctx.limits());
    let stencil = Stencil {
        nx,
        ny,
        wx: weight(&mut b, width, nx)?,
        wy: weight(&mut b, height, ny)?,
    };
    let rhs: Vec<_> = forcing.iter().flatten().cloned().collect();
    let mut x = vec![q(0); rhs.len()];
    let mut residual = rhs.clone();
    let mut direction = residual.clone();
    let mut norm = dot(&mut b, &residual, &residual)?;
    for _ in 0..rhs.len() {
        if norm == q(0) {
            break;
        }
        let image = stencil.apply(&mut b, &direction)?;
        let energy = dot(&mut b, &direction, &image)?;
        require(energy.numerator() > &Integer::zero())?;
        let step = b.quotient(&norm, &energy)?;
        for i in 0..rhs.len() {
            let dx = b.multiply_scalar(&step, &direction[i])?;
            x[i] = b.add_scalar(&x[i], &dx)?;
            let change = b.multiply_scalar(&step, &image[i])?;
            residual[i] = b.subtract_scalar(&residual[i], &change)?;
        }
        let next = dot(&mut b, &residual, &residual)?;
        let ratio = b.quotient(&next, &norm)?;
        for (d, r) in direction.iter_mut().zip(&residual) {
            let scaled = b.multiply_scalar(&ratio, d)?;
            *d = b.add_scalar(r, &scaled)?;
        }
        norm = next;
    }
    require(norm == q(0) && stencil.apply(&mut b, &x)? == rhs)?;
    Ok(x.chunks(nx).map(<[_]>::to_vec).collect())
}

#[test]
fn anisotropic_rectangle() {
    let ctx = EvaluationContext::default();
    let one = solve(&ctx, &q(1), &q(1), &[vec![q(1)]]).unwrap();
    assert_eq!(one[0][0], f(1, 16));
    // hx=1, hy=1/2, diagonal 10 and horizontal entries -1.
    let result = solve(&ctx, &q(3), &q(1), &[vec![q(8), q(19)]]).unwrap();
    assert_eq!(result[0], [q(1), q(2)]);
    assert!(solve(&ctx, &q(0), &q(1), &[vec![q(1)]]).is_err());
}
