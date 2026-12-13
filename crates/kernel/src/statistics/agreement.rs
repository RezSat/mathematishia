//! Paired categorical ratings. Both axes use the same label order.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agreement {
    pub observed_loss: Rational,
    pub independent_loss: Rational,
    pub kappa: Rational,
}

/// None selects ordinary Cohen kappa. Otherwise the supplied matrix gives
/// nonnegative disagreement costs with a zero diagonal.
pub fn kappa(
    ctx: &EvaluationContext,
    counts: &[Vec<u32>],
    costs: Option<&[Vec<Rational>]>,
) -> Result<Agreement, Error> {
    let n = counts.len();
    if n > 64 {
        return Err(Error::UnsupportedSize);
    }
    if n < 2 || counts.iter().any(|r| r.len() != n) {
        return Err(Error::InvalidInput);
    }
    if let Some(w) = costs
        && (w.len() != n || w.iter().any(|r| r.len() != n))
    {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut rows = vec![q(0); n];
    let mut columns = vec![q(0); n];
    let mut total = q(0);
    for (i, row) in counts.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            let value = q(cell as usize);
            admit(ctx, &mut b, &value)?;
            rows[i] = b.add_scalar(&rows[i], &value)?;
            columns[j] = b.add_scalar(&columns[j], &value)?;
        }
        total = b.add_scalar(&total, &rows[i])?;
    }
    if total == q(0) {
        return Err(Error::InvalidInput);
    }
    let mut observed = q(0);
    let mut expected = q(0);
    for (i, row) in counts.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            let unit = q(usize::from(i != j));
            let w = costs.map_or(&unit, |matrix| &matrix[i][j]);
            admit(ctx, &mut b, w)?;
            if w.numerator() < &Integer::zero() || (i == j && *w != q(0)) {
                return Err(Error::InvalidInput);
            }
            let loss = b.multiply_scalar(w, &q(cell as usize))?;
            observed = b.add_scalar(&observed, &loss)?;
            let pairs = b.multiply_scalar(&rows[i], &columns[j])?;
            let chance = b.multiply_scalar(w, &pairs)?;
            expected = b.add_scalar(&expected, &chance)?;
        }
    }
    if expected == q(0) {
        return Err(Error::Undefined);
    }
    let observed_loss = b.quotient(&observed, &total)?;
    let pairs = square(&mut b, &total)?;
    let independent_loss = b.quotient(&expected, &pairs)?;
    let relative = b.quotient(&observed_loss, &independent_loss)?;
    let kappa = b.subtract_scalar(&q(1), &relative)?;
    let scaled = b.multiply_scalar(&observed, &total)?;
    let delta = b.subtract_scalar(&expected, &scaled)?;
    require(b.multiply_scalar(&kappa, &expected)? == delta)?;
    Ok(Agreement {
        observed_loss,
        independent_loss,
        kappa,
    })
}

#[test]
fn loss_scaling_and_degeneracy() {
    let ctx = EvaluationContext::default();
    let counts = [vec![3, 1], vec![1, 3]];
    let costs = [vec![q(0), q(3)], vec![q(3), q(0)]];
    let ordinary = kappa(&ctx, &counts, None).unwrap();
    assert_eq!(ordinary.kappa, frac(1, 2));
    let scaled = kappa(&ctx, &counts, Some(&costs)).unwrap();
    assert_eq!(scaled.kappa, ordinary.kappa);
    assert_eq!(scaled.observed_loss, frac(3, 4));
    assert_eq!(
        kappa(&ctx, &[vec![1, 0], vec![0, 0]], None),
        Err(Error::Undefined)
    );
}
