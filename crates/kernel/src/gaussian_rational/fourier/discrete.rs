//! Exact radix-two transforms for the Gaussian-rational roots of unity.
//! Forward sign is negative. Only the inverse divides by the length.
use super::*;

fn root(index: usize, inverse: bool) -> Complex {
    let sign = if inverse { 1 } else { -1 };
    match index % 4 {
        0 => z(1, 0),
        1 => z(0, sign),
        2 => z(-1, 0),
        _ => z(0, -sign),
    }
}

fn fft(b: &mut WorkBudget, data: &[Complex], inverse: bool) -> Result<Vec<Complex>, Error> {
    let n = data.len();
    if n == 1 {
        return Ok(data.to_vec());
    }
    let even: Vec<_> = data.iter().step_by(2).cloned().collect();
    let odd: Vec<_> = data.iter().skip(1).step_by(2).cloned().collect();
    let left = fft(b, &even, inverse)?;
    let right = fft(b, &odd, inverse)?;
    let mut output = vec![z(0, 0); n];
    for k in 0..n / 2 {
        let rotated = right[k].product(b, &root(4 * k / n, inverse))?;
        output[k] = left[k].sum(b, &rotated)?;
        let negative = rotated.product(b, &z(-1, 0))?;
        output[k + n / 2] = left[k].sum(b, &negative)?;
    }
    Ok(output)
}

/// No padding. Each frequency is checked against the defining sum and
/// the energy identity is checked before applying inverse normalization.
pub fn transform(
    ctx: &EvaluationContext,
    data: &[Complex],
    inverse: bool,
) -> Result<Vec<Complex>, Error> {
    let n = data.len();
    if n == 0 {
        return Err(Error::InvalidInput);
    }
    if !matches!(n, 1 | 2 | 4) {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for x in data {
        x.admit(ctx, &mut b)?;
    }
    let mut output = fft(&mut b, data, inverse)?;
    let mut before = z(0, 0).re;
    let mut after = z(0, 0).re;
    let size = z(n as i32, 0).re;
    for (k, value) in output.iter_mut().enumerate() {
        let mut direct = z(0, 0);
        for (j, x) in data.iter().enumerate() {
            let term = x.product(&mut b, &root(4 * j * k / n, inverse))?;
            direct = direct.sum(&mut b, &term)?;
        }
        require(*value == direct)?;
        let source = data[k].norm(&mut b)?;
        let target = value.norm(&mut b)?;
        before = b.add_scalar(&before, &source)?;
        after = b.add_scalar(&after, &target)?;
        if inverse {
            value.re = b.quotient(&value.re, &size)?;
            value.im = b.quotient(&value.im, &size)?;
        }
    }
    require(b.multiply_scalar(&before, &size)? == after)?;
    Ok(output)
}

#[test]
fn sign_and_normalization() {
    let ctx = EvaluationContext::default();
    let x = [z(0, 0), z(1, 0), z(0, 0), z(0, 0)];
    let y = transform(&ctx, &x, false).unwrap();
    assert_eq!(y, [z(1, 0), z(0, -1), z(-1, 0), z(0, 1)]);
    assert_eq!(transform(&ctx, &y, true).unwrap(), x);
    assert!(transform(&ctx, &x[..3], false).is_err());
}
